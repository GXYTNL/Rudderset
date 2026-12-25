//! Windows 11 Night Light state via CloudStore Bond CompactBinary blob.
//! Minimal state on/off read/write with verify. Settings/schedule remain out of scope.
//! Format reverse-engineered (same layout as MIT win-nightlight-lib); we only touch state.

#![allow(dead_code)]

use new_settings_domain::DomainError;

const STATE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\CloudStore\Store\DefaultAccount\Current\default$windows.data.bluelightreduction.bluelightreductionstate\windows.data.bluelightreduction.bluelightreductionstate";
const VALUE_NAME: &str = "Data";

const CB_MAGIC: [u8; 4] = [0x43, 0x42, 0x01, 0x00];
const MIN_MODIFIED_STEP_SECS: u64 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NightLightStateView {
    pub active: bool,
    pub usable: bool,
    pub modified_unix: u64,
}

fn read_varint(data: &[u8], mut pos: usize) -> Result<(u64, usize), DomainError> {
    let mut value: u64 = 0;
    for shift in (0..64).step_by(7) {
        let byte = *data
            .get(pos)
            .ok_or_else(|| DomainError::ProviderError("nightlight: varint eof".into()))?;
        pos += 1;
        value |= u64::from(byte & 0x7F) << shift;
        if byte < 0x80 {
            return Ok((value, pos));
        }
        if shift >= 63 {
            break;
        }
    }
    Err(DomainError::ProviderError("nightlight: varint overflow".into()))
}

fn write_varint(buf: &mut Vec<u8>, mut value: u64) {
    loop {
        let byte = (value as u8) & 0x7F;
        value >>= 7;
        if value == 0 {
            buf.push(byte);
            return;
        }
        buf.push(byte | 0x80);
    }
}

fn find_second_cb(data: &[u8]) -> Option<usize> {
    let mut first = None;
    let mut i = 0;
    while i + 4 <= data.len() {
        if data[i..i + 4] == CB_MAGIC {
            if first.is_some() {
                return Some(i);
            }
            first = Some(i);
            i += 4;
        } else {
            i += 1;
        }
    }
    None
}

/// Parse Night Light state blob: active iff payload contains field id 0 after CB header.
pub fn parse_state_blob(data: &[u8]) -> Result<NightLightStateView, DomainError> {
    if data.len() < 16 || data.get(0..4) != Some(&CB_MAGIC[..]) {
        return Err(DomainError::ProviderError(
            "nightlight: invalid CloudStore header".into(),
        ));
    }
    let payload_at = find_second_cb(data).ok_or_else(|| {
        DomainError::ProviderError("nightlight: missing state payload".into())
    })?;
    // Modified timestamp: first UInt64 field 0 after outer metadata — scan for 0x06 then varint
    // before payload. Prefer the UInt64 that sits just before the list header 0x2B 0x0E.
    let modified_unix = extract_modified(data, payload_at).unwrap_or(0);

    let payload = &data[payload_at..];
    if payload.len() < 5 || payload[0..4] != CB_MAGIC {
        return Err(DomainError::ProviderError(
            "nightlight: bad payload header".into(),
        ));
    }
    let (active, usable) = parse_payload_flags(&payload[4..])?;
    Ok(NightLightStateView {
        active,
        usable,
        modified_unix,
    })
}

fn extract_modified(data: &[u8], payload_at: usize) -> Option<u64> {
    // Look backwards from payload for pattern: 0x06 <varint> 0x2A 0x2B 0x0E <count>
    // Simpler: find 0x06 before payload_at whose following varint ends near 0x2A.
    let window = &data[..payload_at];
    let mut best = None;
    for i in 0..window.len() {
        if window[i] != 0x06 {
            continue;
        }
        if let Ok((v, end)) = read_varint(window, i + 1) {
            if end < window.len() && window[end] == 0x2A {
                best = Some(v);
            }
        }
    }
    best
}

fn parse_payload_flags(fields: &[u8]) -> Result<(bool, bool), DomainError> {
    let mut pos = 0;
    let mut active = false;
    let mut usable = true;
    while pos < fields.len() {
        let raw = fields[pos];
        pos += 1;
        let type_id = raw & 0x1F;
        let id_bits = raw >> 5;
        if type_id == 0 && id_bits == 0 {
            break; // stop
        }
        if type_id == 1 && id_bits == 0 {
            continue; // stop base
        }
        let id = match id_bits {
            7 => {
                let lo = *fields
                    .get(pos)
                    .ok_or_else(|| DomainError::ProviderError("nightlight: field id eof".into()))?;
                let hi = *fields.get(pos + 1).ok_or_else(|| {
                    DomainError::ProviderError("nightlight: field id eof".into())
                })?;
                pos += 2;
                u16::from_le_bytes([lo, hi])
            }
            6 => {
                let lo = *fields
                    .get(pos)
                    .ok_or_else(|| DomainError::ProviderError("nightlight: field id eof".into()))?;
                pos += 1;
                u16::from(lo)
            }
            small => u16::from(small),
        };
        match type_id {
            2 => {
                // Bool
                let v = *fields
                    .get(pos)
                    .ok_or_else(|| DomainError::ProviderError("nightlight: bool eof".into()))?;
                pos += 1;
                if id == 0 {
                    active = true; // presence of status field => active
                    let _ = v;
                } else if id == 30 {
                    usable = v != 0;
                }
            }
            16 => {
                // Int32 zigzag varint
                let (_v, end) = read_varint(fields, pos)?;
                pos = end;
                if id == 0 {
                    active = true;
                }
            }
            6 | 5 | 4 | 3 | 15 | 17 | 14 => {
                let (_v, end) = read_varint(fields, pos)?;
                pos = end;
                if id == 0 && matches!(type_id, 16 | 2) {
                    active = true;
                }
            }
            7 => pos += 4,
            8 => pos += 8,
            _ => {
                return Err(DomainError::ProviderError(format!(
                    "nightlight: unsupported field type {type_id} id {id}"
                )));
            }
        }
        if id == 0 {
            active = true;
        }
    }
    Ok((active, usable))
}

/// Build a new state blob with desired active flag. Preserves other payload fields.
pub fn set_state_blob_active(data: &[u8], active: bool) -> Result<Vec<u8>, DomainError> {
    let view = parse_state_blob(data)?;
    if view.active == active {
        // Still bump modified so Explorer notices a write.
        return bump_modified(data);
    }
    let payload_at = find_second_cb(data).unwrap();
    let list_meta = find_list_meta(data, payload_at)?;
    let old_payload = data[payload_at..payload_at + list_meta.count as usize].to_vec();
    if old_payload.len() < 4 || old_payload[0..4] != CB_MAGIC {
        return Err(DomainError::ProviderError(
            "nightlight: payload magic mismatch".into(),
        ));
    }
    let new_payload = if active {
        // Insert Int32 status field 0 (=0) right after CB header: bytes 10 00
        let mut p = Vec::with_capacity(old_payload.len() + 2);
        p.extend_from_slice(&old_payload[..4]);
        p.extend_from_slice(&[0x10, 0x00]); // field 0 Int32, zigzag(0)=0
        // Also ensure manual transition cause field 10 if missing: D0 0A 02 (Int32 id 10 = 1)
        let rest = &old_payload[4..];
        if rest.starts_with(&[0x10, 0x00]) {
            // already had status — shouldn't happen
            p.clear();
            p.extend_from_slice(&old_payload);
        } else {
            // Insert manual cause if not present as first field after status
            if rest.starts_with(&[0xD0, 0x0A]) {
                p.extend_from_slice(rest);
            } else {
                p.extend_from_slice(&[0xD0, 0x0A, 0x02]); // cause manual = 1
                p.extend_from_slice(rest);
            }
        }
        p
    } else {
        // Remove leading status field(s) id 0 after header
        let mut p = Vec::with_capacity(old_payload.len());
        p.extend_from_slice(&old_payload[..4]);
        let mut pos = 4;
        while pos < old_payload.len() {
            let raw = old_payload[pos];
            let type_id = raw & 0x1F;
            let id_bits = raw >> 5;
            if type_id == 0 && id_bits == 0 {
                p.extend_from_slice(&old_payload[pos..]);
                break;
            }
            let mut id_len = 0usize;
            let id = match id_bits {
                7 => {
                    id_len = 2;
                    u16::from_le_bytes([old_payload[pos + 1], old_payload[pos + 2]])
                }
                6 => {
                    id_len = 1;
                    u16::from(old_payload[pos + 1])
                }
                small => u16::from(small),
            };
            let value_start = pos + 1 + id_len;
            let value_end = skip_value(&old_payload, value_start, type_id)?;
            if id == 0 {
                // drop this field
                pos = value_end;
                continue;
            }
            p.extend_from_slice(&old_payload[pos..value_end]);
            pos = value_end;
        }
        p
    };

    let mut out = Vec::with_capacity(data.len() + 8);
    out.extend_from_slice(&data[..list_meta.count_pos]);
    write_varint(&mut out, new_payload.len() as u64);
    // skip old count bytes
    let after_count = list_meta.payload_start;
    // data[after_count .. payload_at] should be empty if payload starts immediately;
    // payload_at == after_count typically.
    if after_count != payload_at {
        out.extend_from_slice(&data[after_count..payload_at]);
    }
    out.extend_from_slice(&new_payload);
    // append bytes after old payload
    let old_end = payload_at + list_meta.count as usize;
    out.extend_from_slice(&data[old_end..]);
    bump_modified(&out)
}

struct ListMeta {
    count_pos: usize,
    count: u32,
    payload_start: usize,
}

fn find_list_meta(data: &[u8], payload_at: usize) -> Result<ListMeta, DomainError> {
    // Expect immediately before payload: 2B 0E <varint count>
    if payload_at < 3 {
        return Err(DomainError::ProviderError(
            "nightlight: list header missing".into(),
        ));
    }
    // Search backwards a few bytes for 0x2B 0x0E
    let start = payload_at.saturating_sub(12);
    for i in start..payload_at {
        if data.get(i) == Some(&0x2B) && data.get(i + 1) == Some(&0x0E) {
            let (count, end) = read_varint(data, i + 2)?;
            if end == payload_at && count as usize + payload_at <= data.len() {
                return Ok(ListMeta {
                    count_pos: i + 2,
                    count: count as u32,
                    payload_start: end,
                });
            }
        }
    }
    Err(DomainError::ProviderError(
        "nightlight: Int8 list header not found before payload".into(),
    ))
}

fn skip_value(data: &[u8], pos: usize, type_id: u8) -> Result<usize, DomainError> {
    match type_id {
        2 | 3 | 14 => Ok(pos + 1),
        4 | 5 | 6 | 15 | 16 | 17 => {
            let (_v, end) = read_varint(data, pos)?;
            Ok(end)
        }
        7 => Ok(pos + 4),
        8 => Ok(pos + 8),
        _ => Err(DomainError::ProviderError(format!(
            "nightlight: cannot skip type {type_id}"
        ))),
    }
}

fn bump_modified(data: &[u8]) -> Result<Vec<u8>, DomainError> {
    let payload_at = find_second_cb(data).ok_or_else(|| {
        DomainError::ProviderError("nightlight: missing payload for stamp".into())
    })?;
    // Find UInt64 field 0 (0x06) before 0x2A near payload
    let window_end = payload_at;
    let mut found = None;
    for i in 0..window_end {
        if data[i] != 0x06 {
            continue;
        }
        if let Ok((v, end)) = read_varint(data, i + 1) {
            if end < window_end && data[end] == 0x2A {
                found = Some((i + 1, end, v));
            }
        }
    }
    let (val_start, val_end, old) = found.ok_or_else(|| {
        DomainError::ProviderError("nightlight: modified timestamp not found".into())
    })?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(old);
    let new_val = now.max(old.saturating_add(MIN_MODIFIED_STEP_SECS));
    let mut encoded = Vec::new();
    write_varint(&mut encoded, new_val);
    let mut out = Vec::with_capacity(data.len() + 8);
    out.extend_from_slice(&data[..val_start]);
    out.extend_from_slice(&encoded);
    out.extend_from_slice(&data[val_end..]);
    Ok(out)
}

#[cfg(windows)]
pub fn night_light_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey(STATE_KEY).and_then(|k| k.get_raw_value(VALUE_NAME)) {
        Ok(v) => match parse_state_blob(&v.bytes) {
            Ok(view) => format!(
                "night_light: on={} usable={} modified={} source=CloudStoreState",
                u8::from(view.active),
                u8::from(view.usable),
                view.modified_unix
            ),
            Err(e) => format!("night_light: parse_error={e} ; open_ms-settings:nightlight"),
        },
        Err(_) => "night_light: missing_blob ; open_ms-settings:nightlight".into(),
    }
}

#[cfg(windows)]
pub fn night_light_is_active() -> Result<bool, DomainError> {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey(STATE_KEY)
        .map_err(|e| DomainError::ProviderError(format!("打开夜间模式状态失败: {e}")))?;
    let v = key
        .get_raw_value(VALUE_NAME)
        .map_err(|e| DomainError::ProviderError(format!("读取夜间模式 Data 失败: {e}")))?;
    Ok(parse_state_blob(&v.bytes)?.active)
}

#[cfg(windows)]
pub fn night_light_apply(on: bool) -> Result<String, DomainError> {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(STATE_KEY, KEY_READ | KEY_WRITE)
        .map_err(|e| DomainError::ProviderError(format!("打开夜间模式状态写入失败: {e}")))?;
    let current = key
        .get_raw_value(VALUE_NAME)
        .map_err(|e| DomainError::ProviderError(format!("读取夜间模式 Data 失败: {e}")))?;
    let next = set_state_blob_active(&current.bytes, on)?;
    key.set_raw_value(
        VALUE_NAME,
        &winreg::RegValue {
            bytes: next.clone(),
            vtype: current.vtype,
        },
    )
    .map_err(|e| DomainError::ProviderError(format!("写入夜间模式 Data 失败: {e}")))?;
    let verified = parse_state_blob(&next)?.active;
    if verified != on {
        return Err(DomainError::ProviderError(format!(
            "夜间模式写入后校验失败：want={on} got={verified}"
        )));
    }
    // Re-read from registry for honest verify
    let again = key
        .get_raw_value(VALUE_NAME)
        .map_err(|e| DomainError::ProviderError(format!("回读夜间模式失败: {e}")))?;
    let again_view = parse_state_blob(&again.bytes)?;
    if again_view.active != on {
        return Err(DomainError::ProviderError(format!(
            "夜间模式注册表回读不匹配：want={on} got={}",
            again_view.active
        )));
    }
    Ok(format!(
        "ok; night_light: on={} usable={} modified={} verified=1",
        u8::from(again_view.active),
        u8::from(again_view.usable),
        again_view.modified_unix
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Fixtures from win-nightlight-lib (MIT), STATE_INACTIVE / STATE_ACTIVE
    const STATE_INACTIVE: &[u8] = &[
        0x43, 0x42, 0x01, 0x00, 0x0A, 0x02, 0x01, 0x00, 0x2A, 0x06, 0x89, 0x95, 0xFC, 0xBE, 0x06,
        0x2A, 0x2B, 0x0E, 0x13, 0x43, 0x42, 0x01, 0x00, 0xD0, 0x0A, 0x02, 0xC6, 0x14, 0xA9, 0xF6,
        0xE2, 0xD3, 0xEF, 0xEA, 0xE6, 0xED, 0x01, 0x00, 0x00, 0x00, 0x00,
    ];
    const STATE_ACTIVE: &[u8] = &[
        0x43, 0x42, 0x01, 0x00, 0x0A, 0x02, 0x01, 0x00, 0x2A, 0x06, 0x89, 0x95, 0xFC, 0xBE, 0x06,
        0x2A, 0x2B, 0x0E, 0x15, 0x43, 0x42, 0x01, 0x00, 0x10, 0x00, 0xD0, 0x0A, 0x02, 0xC6, 0x14,
        0xA9, 0xF6, 0xE2, 0xD3, 0xEF, 0xEA, 0xE6, 0xED, 0x01, 0x00, 0x00, 0x00, 0x00,
    ];

    #[test]
    fn parses_inactive_and_active_fixtures() {
        let off = parse_state_blob(STATE_INACTIVE).unwrap();
        assert!(!off.active);
        let on = parse_state_blob(STATE_ACTIVE).unwrap();
        assert!(on.active);
    }

    #[test]
    fn toggles_inactive_to_active_and_back() {
        let on_blob = set_state_blob_active(STATE_INACTIVE, true).unwrap();
        let on = parse_state_blob(&on_blob).unwrap();
        assert!(on.active, "expected active after enable");
        assert!(on.modified_unix >= 2);

        let off_blob = set_state_blob_active(&on_blob, false).unwrap();
        let off = parse_state_blob(&off_blob).unwrap();
        assert!(!off.active, "expected inactive after disable");
    }

    #[test]
    fn enabling_active_is_idempotent_shape() {
        let again = set_state_blob_active(STATE_ACTIVE, true).unwrap();
        assert!(parse_state_blob(&again).unwrap().active);
    }
}
