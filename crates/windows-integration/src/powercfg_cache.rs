//! Single-pass parser & 60s TTL cache for `powercfg /query SCHEME_CURRENT`.
//! Turns 14 separate `powercfg.exe` subprocess spawns into ONE hidden call.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
#[cfg(windows)]
use std::time::Duration;
use std::time::Instant;

/// Standard Microsoft Power Setting GUIDs (lowercase, locale-independent).
pub const GUID_VIDEOIDLE: &str = "3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e";
pub const GUID_STANDBYIDLE: &str = "29f6c1db-86da-48c5-9f05-b07e0550908e";
pub const GUID_HIBERNATEIDLE: &str = "9d7815a6-7ee4-497e-8888-515a05f02364";
pub const GUID_DISKIDLE: &str = "6738e2c4-e8a5-4a42-b16a-e040e769756e";
pub const GUID_LIDACTION: &str = "5ca83367-6e45-459f-a27b-476b1d01c936";
pub const GUID_PBUTTONACTION: &str = "7648efa3-dd9c-4e3e-b566-50f929386280";
pub const GUID_SBUTTONACTION: &str = "96996bc0-ad50-47ec-923b-6f41874dd9eb";

#[derive(Debug, Clone, Default)]
pub struct PowerSettingValues {
    pub ac: Option<u32>,
    pub dc: Option<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct PowerCfgSnapshot {
    pub scheme_header: String,
    pub settings: HashMap<String, PowerSettingValues>,
}

fn extract_hex_u32(line: &str) -> Option<u32> {
    let lower = line.to_ascii_lowercase();
    let idx = lower.find("0x")?;
    let hex: String = lower[idx + 2..]
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    u32::from_str_radix(&hex, 16).ok()
}

fn extract_guid_lower(line: &str) -> Option<String> {
    // Find 8-4-4-4-12 hex GUID anywhere on the line.
    let bytes = line.as_bytes();
    if bytes.len() < 36 {
        return None;
    }
    for i in 0..=bytes.len() - 36 {
        let b = &bytes[i..i + 36];
        if b[8] == b'-'
            && b[13] == b'-'
            && b[18] == b'-'
            && b[23] == b'-'
            && b.iter()
                .enumerate()
                .all(|(pos, ch)| matches!(pos, 8 | 13 | 18 | 23) || ch.is_ascii_hexdigit())
        {
            return Some(std::str::from_utf8(b).ok()?.to_ascii_lowercase());
        }
    }
    None
}

/// Parse the output of `powercfg /query SCHEME_CURRENT` (English or Simplified Chinese).
pub fn parse_powercfg_query(output: &str) -> PowerCfgSnapshot {
    let mut snap = PowerCfgSnapshot::default();
    let mut current_guid: Option<String> = None;
    let mut pending_ac = false;
    let mut pending_dc = false;

    for raw_line in output.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_ascii_lowercase();

        if snap.scheme_header.is_empty()
            && (lower.starts_with("power scheme guid") || line.starts_with("电源方案 GUID"))
        {
            snap.scheme_header = line.to_string();
            continue;
        }

        if lower.starts_with("power setting guid") || line.starts_with("电源设置 GUID") {
            current_guid = extract_guid_lower(line);
            pending_ac = false;
            pending_dc = false;
            continue;
        }

        if lower.starts_with("subgroup guid") || line.starts_with("子组 GUID") {
            current_guid = None;
            pending_ac = false;
            pending_dc = false;
            continue;
        }

        if let Some(ref guid) = current_guid {
            let is_ac = lower.contains("current ac power setting index")
                || line.contains("当前交流电源设置索引");
            let is_dc = lower.contains("current dc power setting index")
                || line.contains("当前直流电源设置索引");

            if is_ac {
                if let Some(v) = extract_hex_u32(line) {
                    snap.settings.entry(guid.clone()).or_default().ac = Some(v);
                    pending_ac = false;
                } else {
                    pending_ac = true;
                    pending_dc = false;
                }
                continue;
            }
            if is_dc {
                if let Some(v) = extract_hex_u32(line) {
                    snap.settings.entry(guid.clone()).or_default().dc = Some(v);
                    pending_dc = false;
                } else {
                    pending_dc = true;
                    pending_ac = false;
                }
                continue;
            }
            if pending_ac {
                if let Some(v) = extract_hex_u32(line) {
                    snap.settings.entry(guid.clone()).or_default().ac = Some(v);
                    pending_ac = false;
                }
            } else if pending_dc {
                if let Some(v) = extract_hex_u32(line) {
                    snap.settings.entry(guid.clone()).or_default().dc = Some(v);
                    pending_dc = false;
                }
            }
        }
    }

    snap
}

#[cfg(windows)]
const CACHE_TTL: Duration = Duration::from_secs(60);

fn cache() -> &'static Mutex<Option<(Instant, PowerCfgSnapshot)>> {
    static CELL: OnceLock<Mutex<Option<(Instant, PowerCfgSnapshot)>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(None))
}

#[allow(dead_code)]
pub fn invalidate_powercfg_cache() {
    if let Ok(mut guard) = cache().lock() {
        *guard = None;
    }
}

#[cfg(windows)]
pub fn get_powercfg_snapshot() -> Result<PowerCfgSnapshot, String> {
    if let Ok(guard) = cache().lock() {
        if let Some((at, snap)) = guard.as_ref() {
            if at.elapsed() < CACHE_TTL {
                return Ok(snap.clone());
            }
        }
    }
    let output = crate::hidden_command("powercfg")
        .args(["/query", "SCHEME_CURRENT"])
        .output()
        .map_err(|e| format!("启动 powercfg 失败: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let snap = parse_powercfg_query(&text);
    if let Ok(mut guard) = cache().lock() {
        *guard = Some((Instant::now(), snap.clone()));
    }
    Ok(snap)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_chinese_and_english_powercfg_query() {
        let sample_zh = r#"
电源方案 GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (平衡)
  子组 GUID: 7516b95f-f776-4464-8c53-06167f40cc99  (显示)
    电源设置 GUID: 3c0bc021-c8a8-4e07-a973-6b14cbcb2b7e  (在此时间后关闭显示)
      当前交流电源设置索引: 0x00000258
      当前直流电源设置索引: 0x0000012c
  子组 GUID: 4f971e89-eebd-4455-a8de-9e59040e7347  (电源按钮和盖子)
    电源设置 GUID: 5ca83367-6e45-459f-a27b-476b1d01c936  (合上盖子操作)
      当前交流电源设置索引: 0x00000001
      当前直流电源设置索引: 0x00000002
    电源设置 GUID: 7648efa3-dd9c-4e3e-b566-50f929386280  (电源按钮操作)
      当前交流电源设置索引: 0x00000003
      当前直流电源设置索引: 0x00000000
"#;
        let snap = parse_powercfg_query(sample_zh);
        assert!(snap.scheme_header.contains("381b4222"));
        let vid = snap.settings.get(GUID_VIDEOIDLE).unwrap();
        assert_eq!(vid.ac, Some(600));
        assert_eq!(vid.dc, Some(300));
        let lid = snap.settings.get(GUID_LIDACTION).unwrap();
        assert_eq!(lid.ac, Some(1));
        assert_eq!(lid.dc, Some(2));
        let pbtn = snap.settings.get(GUID_PBUTTONACTION).unwrap();
        assert_eq!(pbtn.ac, Some(3));
        assert_eq!(pbtn.dc, Some(0));

        let sample_en = r#"
Power Scheme GUID: 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c  (High performance)
  Subgroup GUID: 238c9fa8-0aad-41ed-83f4-97be242c8f20  (Sleep)
    Power Setting GUID: 29f6c1db-86da-48c5-9f05-b07e0550908e  (Sleep after)
      Current AC Power Setting Index: 0x00000708
      Current DC Power Setting Index: 0x00000384
"#;
        let snap_en = parse_powercfg_query(sample_en);
        assert!(snap_en.scheme_header.contains("8c5e7fda"));
        let slp = snap_en.settings.get(GUID_STANDBYIDLE).unwrap();
        assert_eq!(slp.ac, Some(1800));
        assert_eq!(slp.dc, Some(900));
    }
}
