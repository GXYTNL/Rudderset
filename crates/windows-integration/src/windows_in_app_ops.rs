//! Windows native implementations for the 0.1.7 in-app replacements:
//! - Focus Assist / Do Not Disturb & Focus Session
//! - Xbox Networking diagnostics & repair
//! - In-app Disk Cleanup (scan & selectable clean)
//! - In-app Troubleshooters (Network, Audio, Windows Update, Bluetooth, Print Spooler)
//! - Direct Win32 QueryDisplayConfig / SetDisplayConfig (no DisplaySwitch.exe)
//! - In-app Startup Apps (StartupApproved toggle) & Installed Apps (search + uninstall)
//! - Per-user Font Manager (HKCU + %LOCALAPPDATA%MicrosoftWindowsFonts + AddFontResourceW)

use crate::disk_cleanup_format::{format_disk_cleanup_v2_summary, DiskCleanupCategory};
use crate::fonts_format::format_fonts_detailed_summary;
use crate::in_app_ops_format::{
    focus_assist_mode_from_reg, focus_assist_reg_values, format_focus_session_summary,
    format_installed_apps_summary, format_startup_items_summary, format_troubleshoot_summary,
    format_xbox_networking_summary, normalize_focus_assist_mode, parse_focus_duration,
    parse_teredo_output, startup_approved_bytes,
};
use new_settings_domain::DomainError;
use std::ffi::{c_void, OsStr};
use std::net::{TcpStream, ToSocketAddrs};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use winreg::enums::*;
use winreg::{RegKey, RegValue};

const NOTIF_SETTINGS_KEY: &str = r"SoftwareMicrosoftWindowsCurrentVersionNotificationsSettings";
const FOCUS_SESSION_KEY: &str = r"SoftwareRuddersetFocusSession";
const DISPLAY_CACHE_KEY: &str = r"SoftwareRuddersetDisplay";

fn now_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

extern "system" {
    fn LoadLibraryW(lpLibFileName: *const u16) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
}

unsafe fn load_proc(dll: &str, proc_name: &[u8]) -> Option<*mut c_void> {
    let w = wide_null(dll);
    let h = LoadLibraryW(w.as_ptr());
    if h.is_null() {
        return None;
    }
    let p = GetProcAddress(h, proc_name.as_ptr());
    if p.is_null() {
        None
    } else {
        Some(p)
    }
}

// ============================================================================
// 1. Focus Assist & Focus Session
// ============================================================================

pub fn focus_assist_read() -> String {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(NOTIF_SETTINGS_KEY) else {
        return "off".into();
    };
    let toasts: u32 = key.get_value("NOC_GLOBAL_SETTING_TOASTS_ENABLED").unwrap_or(1);
    let critical: u32 = key
        .get_value("NOC_GLOBAL_SETTING_ALLOW_CRITICAL_TOASTS_ABOVE_LOCK")
        .unwrap_or(1);
    focus_assist_mode_from_reg(toasts, critical).to_string()
}

pub fn focus_assist_write(mode: &str) -> Result<String, DomainError> {
    let Some(norm) = normalize_focus_assist_mode(mode) else {
        return Err(DomainError::ValidationFailed(format!(
            "不支持的专注助手模式 '{mode}'（仅支持 off / priority / alarms）"
        )));
    };
    let (toasts, critical) = focus_assist_reg_values(norm).unwrap();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(NOTIF_SETTINGS_KEY)
        .map_err(|e| DomainError::ProviderError(format!("打开通知设置注册表失败: {e}")))?;
    key.set_value("NOC_GLOBAL_SETTING_TOASTS_ENABLED", &toasts)
        .map_err(|e| DomainError::ProviderError(format!("写入通知总开关失败: {e}")))?;
    key.set_value("NOC_GLOBAL_SETTING_ALLOW_CRITICAL_TOASTS_ABOVE_LOCK", &critical)
        .map_err(|e| DomainError::ProviderError(format!("写入锁屏关键通知键值失败: {e}")))?;

    let readback = focus_assist_read();
    if readback != norm {
        return Err(DomainError::ProviderError(format!(
            "专注助手回读不一致: 期望 {norm}，实际 {readback}"
        )));
    }
    Ok(readback)
}

pub fn focus_session_summary() -> String {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (mut duration, mut active, mut end_at, prev_dnd) = match hkcu.open_subkey(FOCUS_SESSION_KEY) {
        Ok(k) => {
            let d: u32 = k.get_value("DurationMin").unwrap_or(25);
            let a: u32 = k.get_value("Active").unwrap_or(0);
            let e_str: String = k.get_value("EndAt").unwrap_or_else(|_| "0".into());
            let e: u64 = e_str.parse().unwrap_or(0);
            let p: String = k.get_value("PrevDnd").unwrap_or_else(|_| "off".into());
            (d, a != 0, e, p)
        }
        Err(_) => (25, false, 0, "off".into()),
    };
    duration = duration.clamp(5, 240);
    if active && end_at > 0 && now_epoch() >= end_at {
        // Session naturally finished -> restore previous DND mode
        let _ = focus_assist_write(&prev_dnd);
        if let Ok((k, _)) = hkcu.create_subkey(FOCUS_SESSION_KEY) {
            let _ = k.set_value("Active", &0u32);
            let _ = k.set_value("EndAt", &"0");
        }
        active = false;
        end_at = 0;
    }
    format_focus_session_summary(duration, active, end_at, &prev_dnd)
}

pub fn focus_session_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "idle" {
        return Ok(focus_session_summary());
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(FOCUS_SESSION_KEY)
        .map_err(|e| DomainError::ProviderError(format!("打开专注时段配置键失败: {e}")))?;

    if let Some(rest) = lower.strip_prefix("duration:") {
        let mins = parse_focus_duration(rest).ok_or_else(|| {
            DomainError::ValidationFailed("专注时长须在 5 至 240 分钟之间".into())
        })?;
        key.set_value("DurationMin", &mins)
            .map_err(|e| DomainError::ProviderError(format!("保存专注时长失败: {e}")))?;
        return Ok(focus_session_summary());
    }
    if lower == "start" || lower.starts_with("start:") {
        let mins = if let Some(rest) = lower.strip_prefix("start:") {
            parse_focus_duration(rest).ok_or_else(|| {
                DomainError::ValidationFailed("专注时长须在 5 至 240 分钟之间".into())
            })?
        } else {
            key.get_value::<u32, _>("DurationMin").unwrap_or(25).clamp(5, 240)
        };
        let already_active: u32 = key.get_value("Active").unwrap_or(0);
        if already_active == 0 {
            let prev = focus_assist_read();
            key.set_value("PrevDnd", &prev)
                .map_err(|e| DomainError::ProviderError(format!("记录原勿扰状态失败: {e}")))?;
        }
        focus_assist_write("priority")?;
        let end_at = now_epoch().saturating_add(u64::from(mins) * 60);
        key.set_value("DurationMin", &mins)
            .map_err(|e| DomainError::ProviderError(format!("写入专注时长失败: {e}")))?;
        key.set_value("Active", &1u32)
            .map_err(|e| DomainError::ProviderError(format!("写入专注状态失败: {e}")))?;
        key.set_value("EndAt", &end_at.to_string())
            .map_err(|e| DomainError::ProviderError(format!("写入结束时间失败: {e}")))?;
        return Ok(focus_session_summary());
    }
    if lower == "stop" {
        let prev: String = key.get_value("PrevDnd").unwrap_or_else(|_| "off".into());
        let _ = focus_assist_write(&prev);
        key.set_value("Active", &0u32)
            .map_err(|e| DomainError::ProviderError(format!("停止专注失败: {e}")))?;
        key.set_value("EndAt", &"0")
            .map_err(|e| DomainError::ProviderError(format!("清除结束时间失败: {e}")))?;
        return Ok(focus_session_summary());
    }
    Err(DomainError::ValidationFailed(format!(
        "未知专注时段命令 '{raw}'（支持: refresh | duration:<分钟> | start:<分钟> | stop）"
    )))
}

// ============================================================================
// 2. Xbox Networking
// ============================================================================

fn tcp_reachable(host_port: &str, timeout_ms: u64) -> bool {
    let Ok(mut addrs) = host_port.to_socket_addrs() else {
        return false;
    };
    let timeout = Duration::from_millis(timeout_ms);
    for addr in addrs.by_ref().take(2) {
        if TcpStream::connect_timeout(&addr, timeout).is_ok() {
            return true;
        }
    }
    false
}

fn query_service_status(name: &str) -> &'static str {
    let Ok(out) = crate::hidden_command("sc").args(["query", name]).output() else {
        return "unknown";
    };
    let text = String::from_utf8_lossy(&out.stdout).to_ascii_uppercase();
    if text.contains("RUNNING") {
        "running"
    } else if text.contains("STOPPED") {
        "stopped"
    } else if text.contains("1060") || !out.status.success() {
        "missing"
    } else {
        "unknown"
    }
}

fn last_xbox_cache() -> &'static Mutex<Option<String>> {
    static CELL: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(None))
}

pub fn xbox_networking_cached_or_idle() -> String {
    if let Ok(g) = last_xbox_cache().lock() {
        if let Some(s) = g.as_ref() {
            return s.clone();
        }
    }
    "xbox_networking: internet=unknown; xbox_live=unknown; teredo=unknown; nat=unknown; services=XboxNetApiSvc:unknown|iphlpsvc:unknown|XblAuthManager:unknown|XblGameSave:unknown; note=click_recheck".into()
}

pub fn xbox_networking_probe(note: &str) -> String {
    let internet_ok = tcp_reachable("www.msftconnecttest.com:80", 1800)
        || tcp_reachable("1.1.1.1:443", 1500);
    let xbox_live_ok = tcp_reachable("xboxlive.com:443", 2000);
    let (teredo, nat) = match crate::hidden_command("netsh")
        .args(["interface", "teredo", "show", "state"])
        .output()
    {
        Ok(o) => parse_teredo_output(&String::from_utf8_lossy(&o.stdout)),
        Err(_) => ("unknown".into(), "unknown".into()),
    };
    let svcs = [
        ("XboxNetApiSvc", query_service_status("XboxNetApiSvc")),
        ("iphlpsvc", query_service_status("iphlpsvc")),
        ("XblAuthManager", query_service_status("XblAuthManager")),
        ("XblGameSave", query_service_status("XblGameSave")),
    ];
    let summary = format_xbox_networking_summary(
        internet_ok,
        xbox_live_ok,
        &teredo,
        &nat,
        &svcs,
        note,
    );
    if let Ok(mut g) = last_xbox_cache().lock() {
        *g = Some(summary.clone());
    }
    summary
}

pub fn xbox_networking_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim().to_ascii_lowercase();
    if c.is_empty() || c == "check" || c == "refresh" || c == "idle" {
        return Ok(xbox_networking_probe("checked"));
    }
    if c == "fix" || c == "repair" {
        let mut any_failed = false;
        let r1 = crate::hidden_command("netsh")
            .args(["interface", "teredo", "set", "state", "type=enterpriseclient"])
            .status();
        if !r1.map(|s| s.success()).unwrap_or(false) {
            let r1b = crate::hidden_command("netsh")
                .args(["interface", "teredo", "set", "state", "type=default"])
                .status();
            if !r1b.map(|s| s.success()).unwrap_or(false) {
                any_failed = true;
            }
        }
        let _ = crate::hidden_command("ipconfig").arg("/flushdns").status();
        for svc in ["iphlpsvc", "XboxNetApiSvc"] {
            if query_service_status(svc) == "stopped" {
                let st = crate::hidden_command("sc").args(["start", svc]).status();
                if !st.map(|s| s.success()).unwrap_or(false) {
                    any_failed = true;
                }
            }
        }
        let note = if any_failed {
            "repaired_partial_may_need_admin"
        } else {
            "repaired_teredo_and_services"
        };
        return Ok(xbox_networking_probe(note));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知 Xbox 网络命令 '{cmd}'（支持: check | fix）"
    )))
}

// ============================================================================
// 3. In-app Disk Cleanup (scan & clean)
// ============================================================================

#[repr(C)]
struct ShQueryRbInfo {
    cb_size: u32,
    i64_size: i64,
    i64_num_items: i64,
}

fn query_recycle_bin_bytes() -> u64 {
    unsafe {
        let Some(p) = load_proc("shell32.dll", b"SHQueryRecycleBinW") else {
            return 0;
        };
        let func: extern "system" fn(*const u16, *mut ShQueryRbInfo) -> i32 = std::mem::transmute(p);
        let mut info = ShQueryRbInfo {
            cb_size: std::mem::size_of::<ShQueryRbInfo>() as u32,
            i64_size: 0,
            i64_num_items: 0,
        };
        if func(std::ptr::null(), &mut info) == 0 && info.i64_size > 0 {
            info.i64_size as u64
        } else {
            0
        }
    }
}

fn empty_recycle_bin() -> Result<u64, String> {
    let before = query_recycle_bin_bytes();
    unsafe {
        let Some(p) = load_proc("shell32.dll", b"SHEmptyRecycleBinW") else {
            return Err("无法加载 shell32.dll SHEmptyRecycleBinW".into());
        };
        let func: extern "system" fn(*mut c_void, *const u16, u32) -> i32 = std::mem::transmute(p);
        // SHERB_NOCONFIRMATION (1) | SHERB_NOPROGRESSUI (2) | SHERB_NOSOUND (4) = 7
        let hr = func(std::ptr::null_mut(), std::ptr::null(), 0x0000_0007);
        // 0 = S_OK, -2147418113 (0x8000FFFF) can happen when already empty
        if hr == 0 || before == 0 {
            let after = query_recycle_bin_bytes();
            Ok(before.saturating_sub(after))
        } else {
            Err(format!("清空回收站返回 HRESULT 0x{:08X}", hr as u32))
        }
    }
}

fn dir_size_bytes(path: &Path, max_depth: usize) -> u64 {
    if max_depth == 0 || !path.exists() {
        return 0;
    }
    let Ok(rd) = std::fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in rd.flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_file() {
            total = total.saturating_add(meta.len());
        } else if meta.is_dir() {
            total = total.saturating_add(dir_size_bytes(&entry.path(), max_depth - 1));
        }
    }
    total
}

fn clean_dir_contents(path: &Path, max_depth: usize) -> u64 {
    if max_depth == 0 || !path.exists() {
        return 0;
    }
    let Ok(rd) = std::fs::read_dir(path) else {
        return 0;
    };
    let mut freed = 0u64;
    for entry in rd.flatten() {
        let p = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_file() {
            let len = meta.len();
            if std::fs::remove_file(&p).is_ok() {
                freed = freed.saturating_add(len);
            }
        } else if meta.is_dir() {
            freed = freed.saturating_add(clean_dir_contents(&p, max_depth - 1));
            let _ = std::fs::remove_dir(&p);
        }
    }
    freed
}

fn thumbcache_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join(r"MicrosoftWindowsExplorer"))
}

fn scan_thumbcache_bytes() -> u64 {
    let Some(dir) = thumbcache_dir() else { return 0 };
    let Ok(rd) = std::fs::read_dir(&dir) else { return 0 };
    let mut total = 0u64;
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if (name.starts_with("thumbcache_") || name.starts_with("iconcache_")) && name.ends_with(".db") {
            if let Ok(m) = entry.metadata() {
                total = total.saturating_add(m.len());
            }
        }
    }
    total
}

fn clean_thumbcache() -> u64 {
    let Some(dir) = thumbcache_dir() else { return 0 };
    let Ok(rd) = std::fs::read_dir(&dir) else { return 0 };
    let mut freed = 0u64;
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if (name.starts_with("thumbcache_") || name.starts_with("iconcache_")) && name.ends_with(".db") {
            let len = entry.metadata().map(|m| m.len()).unwrap_or(0);
            if std::fs::remove_file(entry.path()).is_ok() {
                freed = freed.saturating_add(len);
            }
        }
    }
    freed
}

fn cleanup_paths() -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let user_temp = std::env::temp_dir();
    let sys_root = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:Windows".into()));
    let win_temp = sys_root.join("Temp");
    let wu_cache = sys_root.join(r"SoftwareDistributionDownload");
    let do_cache = sys_root.join(r"ServiceProfilesNetworkServiceAppDataLocalMicrosoftWindowsDeliveryOptimizationCache");
    (user_temp, win_temp, wu_cache, do_cache)
}

fn scan_cleanup_categories() -> Vec<DiskCleanupCategory> {
    let (user_temp, win_temp, wu_cache, do_cache) = cleanup_paths();
    vec![
        DiskCleanupCategory {
            id: "user_temp".into(),
            label: "用户临时文件".into(),
            bytes: dir_size_bytes(&user_temp, 6),
            requires_admin: false,
        },
        DiskCleanupCategory {
            id: "recycle_bin".into(),
            label: "回收站".into(),
            bytes: query_recycle_bin_bytes(),
            requires_admin: false,
        },
        DiskCleanupCategory {
            id: "thumb_cache".into(),
            label: "缩略图与图标缓存".into(),
            bytes: scan_thumbcache_bytes(),
            requires_admin: false,
        },
        DiskCleanupCategory {
            id: "win_temp".into(),
            label: "Windows 临时文件".into(),
            bytes: dir_size_bytes(&win_temp, 6),
            requires_admin: true,
        },
        DiskCleanupCategory {
            id: "wu_cache".into(),
            label: "Windows 更新下载缓存".into(),
            bytes: dir_size_bytes(&wu_cache, 6),
            requires_admin: true,
        },
        DiskCleanupCategory {
            id: "do_cache".into(),
            label: "传递优化缓存".into(),
            bytes: dir_size_bytes(&do_cache, 6),
            requires_admin: true,
        },
    ]
}

fn last_cleanup_cache() -> &'static Mutex<Option<String>> {
    static CELL: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(None))
}

pub fn disk_cleanup_v2_summary() -> String {
    if let Ok(g) = last_cleanup_cache().lock() {
        if let Some(s) = g.as_ref() {
            return s.clone();
        }
    }
    let cats = scan_cleanup_categories();
    let s = format_disk_cleanup_v2_summary(&cats, 0, "in_app_disk_cleanup");
    if let Ok(mut g) = last_cleanup_cache().lock() {
        *g = Some(s.clone());
    }
    s
}

pub fn disk_cleanup_v2_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "scan" || lower == "refresh" || lower == "list" {
        let cats = scan_cleanup_categories();
        let s = format_disk_cleanup_v2_summary(&cats, 0, "in_app_disk_cleanup");
        if let Ok(mut g) = last_cleanup_cache().lock() {
            *g = Some(s.clone());
        }
        return Ok(s);
    }
    if let Some(ids_raw) = lower.strip_prefix("clean:") {
        let selected: Vec<&str> = ids_raw
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        if selected.is_empty() {
            return Err(DomainError::ValidationFailed("请至少选择一个清理类别".into()));
        }
        let (user_temp, win_temp, wu_cache, do_cache) = cleanup_paths();
        let mut freed = 0u64;
        let mut cleaned_ids = Vec::new();
        for id in selected {
            match id {
                "user_temp" => {
                    freed = freed.saturating_add(clean_dir_contents(&user_temp, 6));
                    cleaned_ids.push(id);
                }
                "win_temp" => {
                    freed = freed.saturating_add(clean_dir_contents(&win_temp, 6));
                    cleaned_ids.push(id);
                }
                "recycle_bin" => {
                    if let Ok(f) = empty_recycle_bin() {
                        freed = freed.saturating_add(f);
                    }
                    cleaned_ids.push(id);
                }
                "thumb_cache" => {
                    freed = freed.saturating_add(clean_thumbcache());
                    cleaned_ids.push(id);
                }
                "wu_cache" => {
                    freed = freed.saturating_add(clean_dir_contents(&wu_cache, 6));
                    cleaned_ids.push(id);
                }
                "do_cache" => {
                    freed = freed.saturating_add(clean_dir_contents(&do_cache, 6));
                    cleaned_ids.push(id);
                }
                other => {
                    return Err(DomainError::ValidationFailed(format!(
                        "不支持的磁盘清理类别 '{other}'"
                    )));
                }
            }
        }
        let cats = scan_cleanup_categories();
        let note = format!("cleaned:{}", cleaned_ids.join(","));
        let s = format_disk_cleanup_v2_summary(&cats, freed, &note);
        if let Ok(mut g) = last_cleanup_cache().lock() {
            *g = Some(s.clone());
        }
        return Ok(s);
    }
    if lower == "open" || lower == "launch" {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:Windows".into());
        let exe = PathBuf::from(root).join("System32").join("cleanmgr.exe");
        if exe.is_file() {
            let _ = crate::hidden_command(&exe).spawn();
        }
        return Ok(disk_cleanup_v2_summary());
    }
    Err(DomainError::ValidationFailed(format!(
        "未知磁盘清理命令 '{raw}'（支持: scan | clean:<类别列表>）"
    )))
}

// ============================================================================
// 4. In-app Troubleshooters
// ============================================================================

fn last_troubleshoot_cache() -> &'static Mutex<String> {
    static CELL: OnceLock<Mutex<String>> = OnceLock::new();
    CELL.get_or_init(|| {
        Mutex::new(format_troubleshoot_summary("network", "idle", &[], "ready"))
    })
}

pub fn troubleshoot_summary() -> String {
    last_troubleshoot_cache()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| format_troubleshoot_summary("network", "idle", &[], "ready"))
}

fn restart_service(name: &str) -> bool {
    let _ = crate::hidden_command("sc").args(["stop", name]).status();
    std::thread::sleep(Duration::from_millis(300));
    crate::hidden_command("sc")
        .args(["start", name])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn run_troubleshoot_pack(pack: &str, repair: bool) -> Result<String, DomainError> {
    let mut checks: Vec<(String, String, String)> = Vec::new();
    let mode = if repair { "repair" } else { "diagnose" };
    match pack {
        "network" => {
            if repair {
                let dns_ok = crate::hidden_command("ipconfig")
                    .arg("/flushdns")
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                checks.push((
                    if dns_ok { "pass" } else { "warn" }.into(),
                    "刷新 DNS 缓存".into(),
                    if dns_ok { "已完成 ipconfig /flushdns" } else { "刷新 DNS 失败" }.into(),
                ));
                let ws_ok = crate::hidden_command("netsh")
                    .args(["winsock", "reset"])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                checks.push((
                    if ws_ok { "pass" } else { "warn" }.into(),
                    "重置 Winsock 目录".into(),
                    if ws_ok { "已重置（重启后生效）" } else { "需要管理员权限" }.into(),
                ));
            }
            let dns_ok = "dns.msftncsi.com:80".to_socket_addrs().is_ok();
            checks.push((
                if dns_ok { "pass" } else { "fail" }.into(),
                "DNS 域名解析".into(),
                if dns_ok { "解析正常" } else { "无法解析 dns.msftncsi.com" }.into(),
            ));
            let inet_ok = tcp_reachable("www.msftconnecttest.com:80", 1800)
                || tcp_reachable("1.1.1.1:443", 1500);
            checks.push((
                if inet_ok { "pass" } else { "fail" }.into(),
                "Internet 连通性".into(),
                if inet_ok { "外网 TCP 连通正常" } else { "无法访问外部网络" }.into(),
            ));
            let nla = query_service_status("NlaSvc");
            checks.push((
                if nla == "running" { "pass" } else { "warn" }.into(),
                "网络位置感知服务 (NlaSvc)".into(),
                format!("当前状态: {nla}"),
            ));
        }
        "audio" => {
            for (svc, label) in [
                ("AudioEndpointBuilder", "Windows Audio Endpoint Builder"),
                ("Audiosrv", "Windows Audio (Audiosrv)"),
            ] {
                if repair {
                    let ok = restart_service(svc);
                    checks.push((
                        if ok { "pass" } else { "warn" }.into(),
                        format!("重启 {label}"),
                        if ok { "重启命令已执行" } else { "重启需管理员权限或服务已运行" }.into(),
                    ));
                }
                let st = query_service_status(svc);
                checks.push((
                    if st == "running" { "pass" } else { "fail" }.into(),
                    label.into(),
                    format!("当前状态: {st}"),
                ));
            }
        }
        "windows_update" => {
            for (svc, label) in [
                ("wuauserv", "Windows Update (wuauserv)"),
                ("bits", "后台智能传输服务 (BITS)"),
                ("cryptsvc", "加密服务 (CryptSvc)"),
            ] {
                if repair && query_service_status(svc) != "running" {
                    let ok = restart_service(svc);
                    checks.push((
                        if ok { "pass" } else { "warn" }.into(),
                        format!("启动 {label}"),
                        if ok { "已尝试启动服务" } else { "启动需管理员权限" }.into(),
                    ));
                }
                let st = query_service_status(svc);
                checks.push((
                    if st == "running" { "pass" } else { "warn" }.into(),
                    label.into(),
                    format!("当前状态: {st}"),
                ));
            }
        }
        "bluetooth" => {
            if repair {
                let ok = restart_service("bthserv");
                checks.push((
                    if ok { "pass" } else { "warn" }.into(),
                    "重启蓝牙支持服务 (bthserv)".into(),
                    if ok { "重启命令已执行" } else { "重启需管理员权限" }.into(),
                ));
            }
            let st = query_service_status("bthserv");
            checks.push((
                if st == "running" { "pass" } else { "warn" }.into(),
                "蓝牙支持服务 (bthserv)".into(),
                format!("当前状态: {st}"),
            ));
        }
        "print_spooler" => {
            let spool_dir = PathBuf::from(
                std::env::var("SystemRoot").unwrap_or_else(|_| r"C:Windows".into()),
            )
            .join(r"System32spoolPRINTERS");
            if repair {
                let _ = crate::hidden_command("sc").args(["stop", "Spooler"]).status();
                std::thread::sleep(Duration::from_millis(300));
                let _ = clean_dir_contents(&spool_dir, 2);
                let ok = crate::hidden_command("sc")
                    .args(["start", "Spooler"])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                checks.push((
                    if ok { "pass" } else { "warn" }.into(),
                    "清理打印队列并重启 Spooler".into(),
                    if ok { "队列已清理并重启服务" } else { "需要管理员权限" }.into(),
                ));
            }
            let st = query_service_status("Spooler");
            checks.push((
                if st == "running" { "pass" } else { "fail" }.into(),
                "打印后台处理服务 (Spooler)".into(),
                format!("当前状态: {st}"),
            ));
            let queued = std::fs::read_dir(&spool_dir)
                .map(|rd| rd.flatten().count())
                .unwrap_or(0);
            checks.push((
                if queued == 0 { "pass" } else { "warn" }.into(),
                "卡住的打印队列文件".into(),
                format!("检测到 {queued} 个队列文件"),
            ));
        }
        _ => {
            return Err(DomainError::ValidationFailed(format!(
                "未知疑难解答包 '{pack}'（支持: network | audio | windows_update | bluetooth | print_spooler）"
            )));
        }
    }
    let has_fail = checks.iter().any(|c| c.0 == "fail");
    let has_warn = checks.iter().any(|c| c.0 == "warn");
    let note = if has_fail {
        "found_issues"
    } else if has_warn {
        "completed_with_warnings"
    } else {
        "all_checks_passed"
    };
    let summary = format_troubleshoot_summary(pack, mode, &checks, note);
    if let Ok(mut g) = last_troubleshoot_cache().lock() {
        *g = summary.clone();
    }
    Ok(summary)
}

pub fn troubleshoot_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim().to_ascii_lowercase();
    if raw.is_empty() || raw == "idle" || raw == "refresh" {
        return Ok(troubleshoot_summary());
    }
    if let Some(pack) = raw.strip_prefix("diagnose:") {
        return run_troubleshoot_pack(pack.trim(), false);
    }
    if let Some(pack) = raw.strip_prefix("repair:") {
        return run_troubleshoot_pack(pack.trim(), true);
    }
    // Backward-compatible bare pack name runs diagnostics
    run_troubleshoot_pack(&raw, false)
}

// ============================================================================
// 5. Multiple Displays Projection via Win32 QueryDisplayConfig / SetDisplayConfig
// ============================================================================

const QDC_DATABASE_CURRENT: u32 = 0x0000_0004;
const SDC_APPLY: u32 = 0x0000_0080;
const SDC_TOPOLOGY_INTERNAL: u32 = 0x0000_0001;
const SDC_TOPOLOGY_CLONE: u32 = 0x0000_0002;
const SDC_TOPOLOGY_EXTEND: u32 = 0x0000_0004;
const SDC_TOPOLOGY_EXTERNAL: u32 = 0x0000_0008;

pub fn multiple_displays_read() -> String {
    unsafe {
        if let (Some(p_sizes), Some(p_query)) = (
            load_proc("user32.dll", b"GetDisplayConfigBufferSizes\0"),
            load_proc("user32.dll", b"QueryDisplayConfig\0"),
        ) {
            let get_sizes: extern "system" fn(u32, *mut u32, *mut u32) -> i32 =
                std::mem::transmute(p_sizes);
            let query_cfg: extern "system" fn(
                u32,
                *mut u32,
                *mut u8,
                *mut u32,
                *mut u8,
                *mut u32,
            ) -> i32 = std::mem::transmute(p_query);

            let mut path_count = 0u32;
            let mut mode_count = 0u32;
            if get_sizes(QDC_DATABASE_CURRENT, &mut path_count, &mut mode_count) == 0 {
                let mut paths = vec![0u8; (path_count as usize).max(1) * 72];
                let mut modes = vec![0u8; (mode_count as usize).max(1) * 64];
                let mut topology_id = 0u32;
                if query_cfg(
                    QDC_DATABASE_CURRENT,
                    &mut path_count,
                    paths.as_mut_ptr(),
                    &mut mode_count,
                    modes.as_mut_ptr(),
                    &mut topology_id,
                ) == 0
                {
                    return match topology_id {
                        1 => "internal".into(),
                        2 => "clone".into(),
                        4 => "extend".into(),
                        8 => "external".into(),
                        _ => "extend".into(),
                    };
                }
            }
        }
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey(DISPLAY_CACHE_KEY)
        .and_then(|k| k.get_value::<String, _>("ProjectionMode"))
        .unwrap_or_else(|_| "extend".into())
}

pub fn multiple_displays_write(mode: &str) -> Result<(), DomainError> {
    let flag = match mode {
        "internal" => SDC_TOPOLOGY_INTERNAL,
        "clone" => SDC_TOPOLOGY_CLONE,
        "extend" => SDC_TOPOLOGY_EXTEND,
        "external" => SDC_TOPOLOGY_EXTERNAL,
        _ => {
            return Err(DomainError::ValidationFailed(format!(
                "不支持的投影模式 '{mode}'（支持: internal | clone | extend | external）"
            )));
        }
    };
    let rc = unsafe {
        let Some(p_set) = load_proc("user32.dll", b"SetDisplayConfig\0") else {
            return Err(DomainError::ProviderError(
                "无法从 user32.dll 加载 SetDisplayConfig".into(),
            ));
        };
        let set_cfg: extern "system" fn(u32, *const c_void, u32, *const c_void, u32) -> i32 =
            std::mem::transmute(p_set);
        set_cfg(0, std::ptr::null(), 0, std::ptr::null(), SDC_APPLY | flag)
    };
    if rc != 0 {
        return Err(DomainError::ProviderError(format!(
            "Win32 SetDisplayConfig 切换投影模式失败（错误码 {rc}；单显示器环境下可能无法切换至复制或第二屏幕）"
        )));
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok((k, _)) = hkcu.create_subkey(DISPLAY_CACHE_KEY) {
        let _ = k.set_value("ProjectionMode", &mode);
    }
    Ok(())
}

// ============================================================================
// 6. In-app Startup Apps (StartupApproved toggle) & Installed Apps
// ============================================================================


fn friendly_startup_display_name(name: &str, command: &str) -> String {
    let n = name.trim();
    let lower = n.to_ascii_lowercase();
    let cleaned = if lower.starts_with("googlechromeautolaunch_") {
        "Google Chrome".to_string()
    } else if lower.starts_with("electron.app.") {
        n.split('.').last().unwrap_or(n).replace('-', " ").to_string()
    } else if n.contains('_') && n.len() > 24 {
        // Prefer executable stem when the Run value looks like a generated id.
        exe_stem_from_command(command).unwrap_or_else(|| n.to_string())
    } else {
        n.to_string()
    };
    if cleaned.trim().is_empty() { n.to_string() } else { cleaned }
}

fn exe_stem_from_command(command: &str) -> Option<String> {
    let cmd = command.trim().trim_matches('"');
    if cmd.is_empty() { return None; }
    let path = cmd.split_whitespace().next()?.trim_matches('"');
    let path = std::path::Path::new(path);
    path.file_stem().map(|s| s.to_string_lossy().to_string())
}
pub fn startup_items_summary() -> String {
    let items = crate::advanced_inventory::collect_startups_only();
    let rows: Vec<(String, bool, String, String, String, String, bool)> = items
        .into_iter()
        .map(|s| {
            let name = friendly_startup_display_name(&s.name, &s.command);
            (s.id, s.enabled, name, s.publisher, s.command, s.impact, s.can_toggle)
        })
        .collect();
    format_startup_items_summary(&rows)
}

pub fn set_startup_item_enabled(id: &str, enabled: bool) -> Result<(), DomainError> {
    let items = crate::advanced_inventory::collect_startups_only();
    let target = items
        .into_iter()
        .find(|s| s.id.eq_ignore_ascii_case(id))
        .ok_or_else(|| DomainError::ValidationFailed(format!("未找到开机启动项 '{id}'")))?;

    let lower_id = target.id.to_ascii_lowercase();
    let (root, sub) = if lower_id.starts_with(r"hkcu\software\microsoft\windows\currentversion\run::") {
        (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run")
    } else if lower_id.starts_with(r"hklm\software\microsoft\windows\currentversion\run::") {
        (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run")
    } else if lower_id.starts_with(r"hklm\software\wow6432node\microsoft\windows\currentversion\run::") {
        (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32")
    } else if lower_id.starts_with("folder::当前用户启动文件夹::") {
        (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder")
    } else if lower_id.starts_with("folder::所有用户启动文件夹::") {
        (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder")
    } else if lower_id.starts_with("startup_task::hkcu::") {
        (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupTask")
    } else if lower_id.starts_with("startup_task::hklm::") {
        (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupTask")
    } else if lower_id.starts_with("scheduled_task::") || !target.can_toggle {
        return Err(DomainError::OperationNotPermitted(
            target.id,
            "计划任务仅为只读列举，不在应用内启停".into(),
        ));
    } else {
        return Err(DomainError::OperationNotPermitted(
            target.id,
            "一次性 RunOnce 启动项不支持通过 StartupApproved 启停".into(),
        ));
    };

    let bytes = startup_approved_bytes(enabled);
    let hive = RegKey::predef(root);
    let (key, _) = hive
        .create_subkey(sub)
        .map_err(|e| DomainError::ProviderError(format!("写入 StartupApproved 注册表失败（本机项可能需要管理员权限）: {e}")))?;
    let val = RegValue {
        bytes: bytes.to_vec(),
        vtype: REG_BINARY,
    };
    key.set_raw_value(&target.name, &val)
        .map_err(|e| DomainError::ProviderError(format!("设置启动项状态失败: {e}")))?;
    Ok(())
}

pub fn startup_items_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "idle" {
        return Ok(startup_items_summary());
    }
    if let Some(id) = raw.strip_prefix("enable:") {
        set_startup_item_enabled(id.trim(), true)?;
        return Ok(startup_items_summary());
    }
    if let Some(id) = raw.strip_prefix("disable:") {
        set_startup_item_enabled(id.trim(), false)?;
        return Ok(startup_items_summary());
    }
    Err(DomainError::ValidationFailed(format!(
        "未知启动项命令 '{raw}'（支持: refresh | enable:<id> | disable:<id>）"
    )))
}

struct InstalledAppEntry {
    name: String,
    version: String,
    publisher: String,
    uninstall_cmd: String,
}

fn collect_installed_apps_with_uninstall() -> Vec<InstalledAppEntry> {
    let roots: [(winreg::HKEY, &str, u32); 3] = [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall", 0),
        (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", 0),
    ];
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (root, path, flags) in roots {
        let Ok(key) = RegKey::predef(root).open_subkey_with_flags(path, KEY_READ | flags) else {
            continue;
        };
        for sub_name in key.enum_keys().flatten() {
            let Ok(sub) = key.open_subkey_with_flags(&sub_name, KEY_READ | flags) else {
                continue;
            };
            let display_name: String = match sub.get_value("DisplayName") {
                Ok(v) => v,
                Err(_) => continue,
            };
            if display_name.trim().is_empty() {
                continue;
            }
            let sys_comp: Option<u32> = sub.get_value("SystemComponent").ok();
            let rel_type: Option<String> = sub.get_value("ReleaseType").ok();
            let parent: Option<String> = sub.get_value("ParentKeyName").ok();
            if crate::advanced_inventory::is_hidden_uninstall_entry(
                sys_comp,
                rel_type.as_deref(),
                parent.as_deref(),
                &display_name,
            ) {
                continue;
            }
            let version: String = sub.get_value("DisplayVersion").unwrap_or_default();
            let dedupe = format!("{}|{}", display_name.trim().to_lowercase(), version.trim().to_lowercase());
            if !seen.insert(dedupe) {
                continue;
            }
            let publisher: String = sub.get_value("Publisher").unwrap_or_default();
            let uninstall_cmd: String = sub
                .get_value("UninstallString")
                .or_else(|_| sub.get_value("QuietUninstallString"))
                .unwrap_or_default();
            out.push(InstalledAppEntry {
                name: display_name,
                version,
                publisher,
                uninstall_cmd,
            });
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

pub fn installed_apps_v2_summary() -> String {
    let apps = collect_installed_apps_with_uninstall();
    let rows: Vec<(String, String, String, bool)> = apps
        .into_iter()
        .map(|a| (a.name, a.version, a.publisher, !a.uninstall_cmd.trim().is_empty()))
        .collect();
    format_installed_apps_summary(&rows)
}

pub fn installed_apps_v2_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "idle" {
        return Ok(installed_apps_v2_summary());
    }
    if let Some(name) = raw.strip_prefix("uninstall:") {
        let target_name = name.trim();
        let apps = collect_installed_apps_with_uninstall();
        let app = apps
            .into_iter()
            .find(|a| a.name.eq_ignore_ascii_case(target_name))
            .ok_or_else(|| DomainError::ValidationFailed(format!("未找到已安装应用 '{target_name}'")))?;
        let ucmd = app.uninstall_cmd.trim();
        if ucmd.is_empty() {
            return Err(DomainError::ProviderError(format!(
                "应用 '{target_name}' 未注册 UninstallString，无法直接启动卸载程序"
            )));
        }
        crate::hidden_command("cmd")
            .args(["/C", "start", "", ucmd])
            .spawn()
            .map_err(|e| DomainError::ProviderError(format!("启动卸载程序失败: {e}")))?;
        return Ok(installed_apps_v2_summary());
    }
    Err(DomainError::ValidationFailed(format!(
        "未知已安装应用命令 '{raw}'（支持: refresh | uninstall:<应用名>）"
    )))
}

// ============================================================================
// 7. Fonts Detailed Enumeration & Per-User Install/Uninstall
// ============================================================================

const FONTS_REG_PATH: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts";

fn enum_font_entries(root: winreg::HKEY) -> Vec<(String, String)> {
    use std::os::windows::ffi::OsStringExt;
    let hive = RegKey::predef(root);
    let Ok(key) = hive.open_subkey_with_flags(FONTS_REG_PATH, KEY_READ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (name, val) in key.enum_values().flatten() {
        let file = match val.vtype {
            REG_SZ | REG_EXPAND_SZ => {
                let u16s: Vec<u16> = val
                    .bytes
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .take_while(|c| *c != 0)
                    .collect();
                std::ffi::OsString::from_wide(&u16s)
                    .to_string_lossy()
                    .to_string()
            }
            _ => String::new(),
        };
        if !name.trim().is_empty() {
            out.push((name, file));
        }
    }
    out
}

pub fn fonts_detailed_summary() -> String {
    let machine = enum_font_entries(HKEY_LOCAL_MACHINE);
    let user = enum_font_entries(HKEY_CURRENT_USER);
    format_fonts_detailed_summary(&machine, &user)
}

fn notify_font_change(path: &Path, add: bool) {
    unsafe {
        let w = wide_null(&path.to_string_lossy());
        if add {
            if let Some(p) = load_proc("gdi32.dll", b"AddFontResourceW\0") {
                let f: extern "system" fn(*const u16) -> i32 = std::mem::transmute(p);
                let _ = f(w.as_ptr());
            }
        } else if let Some(p) = load_proc("gdi32.dll", b"RemoveFontResourceW\0") {
            let f: extern "system" fn(*const u16) -> i32 = std::mem::transmute(p);
            let _ = f(w.as_ptr());
        }
        if let Some(p) = load_proc("user32.dll", b"SendMessageTimeoutW\0") {
            let f: extern "system" fn(
                *mut c_void,
                u32,
                usize,
                isize,
                u32,
                u32,
                *mut usize,
            ) -> isize = std::mem::transmute(p);
            let mut res = 0usize;
            let _ = f(0xffff as *mut c_void, 0x001D, 0, 0, 2, 1000, &mut res);
        }
    }
}

pub fn fonts_install_user(path_raw: &str) -> Result<String, DomainError> {
    let p_str = path_raw.trim().trim_matches('"');
    if p_str.is_empty() {
        return Err(DomainError::ValidationFailed("安装字体路径不能为空".into()));
    }
    let src = PathBuf::from(p_str);
    if !src.is_file() {
        return Err(DomainError::ValidationFailed(format!(
            "找不到字体文件: {}",
            src.display()
        )));
    }
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "ttf" | "otf" | "ttc" | "fon") {
        return Err(DomainError::ValidationFailed(
            "仅支持 .ttf / .otf / .ttc / .fon 字体文件".into(),
        ));
    }
    let local_app = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| DomainError::ProviderError("无法读取 LOCALAPPDATA 环境变量".into()))?;
    let user_fonts_dir = PathBuf::from(local_app).join(r"Microsoft\Windows\Fonts");
    std::fs::create_dir_all(&user_fonts_dir)
        .map_err(|e| DomainError::ProviderError(format!("创建用户字体目录失败: {e}")))?;

    let file_name = src
        .file_name()
        .ok_or_else(|| DomainError::ValidationFailed("无效字体文件名".into()))?;
    let dest = user_fonts_dir.join(file_name);
    std::fs::copy(&src, &dest)
        .map_err(|e| DomainError::ProviderError(format!("复制字体文件失败: {e}")))?;

    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("User Font");
    let suffix = if ext == "otf" { "(OpenType)" } else { "(TrueType)" };
    let display_name = format!("{stem} {suffix}");
    let dest_str = dest.to_string_lossy().to_string();

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(FONTS_REG_PATH)
        .map_err(|e| DomainError::ProviderError(format!("打开用户字体注册表失败: {e}")))?;
    key.set_value(&display_name, &dest_str)
        .map_err(|e| DomainError::ProviderError(format!("注册用户字体失败: {e}")))?;

    notify_font_change(&dest, true);
    Ok(format!("installed={display_name} ; {}", fonts_detailed_summary()))
}

pub fn fonts_uninstall_user(display_name: &str) -> Result<String, DomainError> {
    let target = display_name.trim();
    if target.is_empty() {
        return Err(DomainError::ValidationFailed("字体名称不能为空".into()));
    }
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(FONTS_REG_PATH, KEY_READ | KEY_WRITE)
        .map_err(|_| {
            DomainError::OperationNotPermitted(
                "personalization.fonts_installed".into(),
                format!("'{target}' 不是当前用户安装的字体，拒绝卸载系统字体"),
            )
        })?;
    let file_val: String = key.get_value(target).map_err(|_| {
        DomainError::OperationNotPermitted(
            "personalization.fonts_installed".into(),
            format!("'{target}' 为系统字体或不存在于用户字体注册表，拒绝卸载"),
        )
    })?;
    let file_path = PathBuf::from(&file_val);
    notify_font_change(&file_path, false);
    key.delete_value(target)
        .map_err(|e| DomainError::ProviderError(format!("删除用户字体注册表项失败: {e}")))?;
    if file_path.is_file() {
        let _ = std::fs::remove_file(&file_path);
    }
    Ok(format!("uninstalled={target} ; {}", fonts_detailed_summary()))
}

pub fn fonts_installed_v2_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "idle" || lower == "list" {
        return Ok(fonts_detailed_summary());
    }
    if lower == "open" {
        crate::hidden_command("explorer.exe")
            .arg("shell:Fonts")
            .spawn()
            .map_err(|e| DomainError::ProviderError(format!("打开字体文件夹失败: {e}")))?;
        return Ok(fonts_detailed_summary());
    }
    if let Some(p) = raw.strip_prefix("install:") {
        return fonts_install_user(p);
    }
    if let Some(n) = raw.strip_prefix("confirm_uninstall:") {
        return fonts_uninstall_user(n);
    }
    Err(DomainError::ValidationFailed(
        "已安装字体命令: refresh | install:<path> | confirm_uninstall:<name> | open".into(),
    ))
}
