//! Read-only inventory used by the Advanced System Management page.
//!
//! Pure helpers (startup approval decoding, start-type labels, filters) compile on every
//! platform so they can be unit tested on Linux. The actual enumeration is Windows-only and
//! uses the registry, the Service Control Manager and SetupAPI in-process: no subprocesses,
//! therefore no console windows.

/// Decode a StartupApproved REG_BINARY value.
///
/// Observed layout: the first byte is even (0x02, 0x06) when the entry is enabled and odd
/// (0x03, 0x07) when the user disabled it in Task Manager / Settings. A missing or empty
/// value means "never toggled", which Windows treats as enabled.
pub fn startup_approved_enabled(bytes: Option<&[u8]>) -> bool {
    match bytes.and_then(|b| b.first()) {
        Some(first) => first % 2 == 0,
        None => true,
    }
}

/// Map the Services\<name>\Start DWORD to a Chinese start-type label.
pub fn start_type_label(start: Option<u32>, delayed_auto: bool) -> String {
    match start {
        Some(0) => "引导 (Boot)".into(),
        Some(1) => "系统 (System)".into(),
        Some(2) if delayed_auto => "自动（延迟启动）".into(),
        Some(2) => "自动".into(),
        Some(3) => "手动".into(),
        Some(4) => "禁用".into(),
        Some(other) => format!("未知 ({other})"),
        None => "未知".into(),
    }
}

/// Service / driver runtime state label (SERVICE_STATUS_PROCESS.dwCurrentState).
pub fn service_state_label(state: u32) -> &'static str {
    match state {
        1 => "已停止",
        2 => "正在启动",
        3 => "正在停止",
        4 => "正在运行",
        5 => "正在继续",
        6 => "正在暂停",
        7 => "已暂停",
        _ => "未知",
    }
}

/// Driver service types: kernel (1), file system (2), recognizer (8), adapter (4).
pub fn is_driver_type(service_type: u32) -> bool {
    let base = service_type & 0x0f;
    matches!(base, 1 | 2 | 4 | 8) && service_type & 0x30 == 0
}

pub fn driver_type_label(service_type: u32) -> &'static str {
    match service_type & 0x0f {
        1 => "内核驱动",
        2 => "文件系统驱动",
        4 => "适配器驱动",
        8 => "识别器驱动",
        _ => "驱动",
    }
}

/// Indirect registry strings look like "@%SystemRoot%\system32\x.dll,-123" or "@x.dll,-1".
/// They cannot be resolved without loading the resource, so callers fall back to the key name.
pub fn is_indirect_string(s: &str) -> bool {
    s.trim_start().starts_with('@')
}

pub fn clean_display(value: Option<String>, fallback: &str) -> String {
    match value {
        Some(v) if !v.trim().is_empty() && !is_indirect_string(&v) => v,
        _ => fallback.to_string(),
    }
}

/// Installed-software entries that are updates / hotfixes or hidden system components.
pub fn is_hidden_uninstall_entry(
    system_component: Option<u32>,
    release_type: Option<&str>,
    parent_key_name: Option<&str>,
    display_name: &str,
) -> bool {
    if system_component == Some(1) {
        return true;
    }
    if parent_key_name.map(|p| !p.trim().is_empty()).unwrap_or(false) {
        return true;
    }
    if let Some(rt) = release_type {
        let rt = rt.to_ascii_lowercase();
        if rt.contains("update") || rt.contains("hotfix") {
            return true;
        }
    }
    let n = display_name.trim();
    n.starts_with("KB") && n.len() > 2 && n[2..].chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)
        || n.contains("(KB")
}

/// Skip startup-folder bookkeeping files.
pub fn is_startup_folder_entry(file_name: &str) -> bool {
    let lower = file_name.to_ascii_lowercase();
    !(lower == "desktop.ini" || lower.starts_with('.'))
}

/// Rough startup-impact label for UI gating (not Windows Appraiser telemetry).
pub fn estimate_startup_impact(name: &str, command: &str, machine_wide: bool) -> &'static str {
    let hay = format!("{name} {command}").to_ascii_lowercase();
    if hay.contains("securityhealth")
        || hay.contains("defender")
        || hay.contains("msascuil")
        || hay.contains("antivirus")
        || hay.contains("lsa")
    {
        return "高";
    }
    if machine_wide
        || hay.contains("nvidia")
        || hay.contains("realtek")
        || hay.contains("igfx")
        || hay.contains("adobe")
        || hay.contains("steam")
        || hay.contains("discord")
        || hay.contains("chrome")
        || hay.contains("msedge")
        || hay.contains("office")
        || hay.contains("teams")
        || hay.contains("onedrive")
        || hay.contains("dropbox")
        || hay.contains("itunes")
        || hay.contains("ccleaner")
    {
        return "中";
    }
    "低"
}


#[cfg(windows)]
pub use win::{collect_advanced_snapshot, collect_startups_only};

#[cfg(windows)]
mod win {
    use super::*;
    use new_settings_domain::{
        AdvancedSnapshot, DriverItem, InstalledAppItem, ProcessItem, ProviderMode, RiskLevel,
        ServiceItem, StartupItem,
    };
    use std::collections::{BTreeMap, HashMap, HashSet};
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;
    use sysinfo::System;
    use winreg::enums::*;
    use winreg::RegKey;
    use winreg::RegValue;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const RUN_ONCE: &str = r"Software\Microsoft\Windows\CurrentVersion\RunOnce";
    const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

    fn value_to_string(v: &RegValue) -> String {
        match v.vtype {
            REG_SZ | REG_EXPAND_SZ => {
                let u16s: Vec<u16> = v
                    .bytes
                    .chunks_exact(2)
                    .map(|c| u16::from_le_bytes([c[0], c[1]]))
                    .take_while(|c| *c != 0)
                    .collect();
                OsString::from_wide(&u16s).to_string_lossy().to_string()
            }
            _ => String::from_utf8_lossy(&v.bytes).trim_end_matches('\0').to_string(),
        }
    }

    fn approved_map(root: &RegKey, sub: &str) -> HashMap<String, bool> {
        let mut map = HashMap::new();
        let path = format!("{APPROVED}\\{sub}");
        if let Ok(key) = root.open_subkey_with_flags(&path, KEY_READ) {
            for item in key.enum_values().flatten() {
                map.insert(item.0.to_lowercase(), startup_approved_enabled(Some(&item.1.bytes)));
            }
        }
        map
    }

    fn collect_run_key(
        root: &RegKey,
        root_label: &str,
        path: &str,
        flags: u32,
        approved: &HashMap<String, bool>,
        source_zh: &str,
        out: &mut Vec<StartupItem>,
        seen: &mut HashSet<String>,
    ) {
        let Ok(key) = root.open_subkey_with_flags(path, KEY_READ | flags) else {
            return;
        };
        for (name, value) in key.enum_values().flatten() {
            let id = format!("{root_label}\\{path}::{name}").to_lowercase();
            if !seen.insert(id.clone()) {
                continue;
            }
            let enabled = approved.get(&name.to_lowercase()).copied().unwrap_or(true);
            let command = value_to_string(&value);
            let machine_wide = root_label.eq_ignore_ascii_case("HKLM");
            let impact = estimate_startup_impact(&name, &command, machine_wide).to_string();
            out.push(StartupItem {
                id,
                name,
                command,
                location: format!("{root_label}\\{path}"),
                enabled,
                impact,
                publisher: source_zh.into(),
                can_toggle: true,
                source: if path.contains("RunOnce") { "run_once".into() } else { "run".into() },
            });
        }
    }

    fn collect_startup_folder(
        dir: Option<PathBuf>,
        label: &str,
        approved: &HashMap<String, bool>,
        out: &mut Vec<StartupItem>,
    ) {
        let Some(dir) = dir else { return };
        let Ok(entries) = std::fs::read_dir(&dir) else { return };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !entry.path().is_file() || !is_startup_folder_entry(&name) {
                continue;
            }
            let enabled = approved.get(&name.to_lowercase()).copied().unwrap_or(true);
            let command = entry.path().to_string_lossy().to_string();
            let machine_wide = label.contains("所有用户");
            let impact = estimate_startup_impact(&name, &command, machine_wide).to_string();
            out.push(StartupItem {
                id: format!("folder::{label}::{name}").to_lowercase(),
                name,
                command,
                location: format!("{label} ({})", dir.to_string_lossy()),
                enabled,
                impact,
                publisher: "启动文件夹".into(),
                can_toggle: true,
                source: "folder".into(),
            });
        }
    }

    pub fn collect_startups_only() -> Vec<StartupItem> {
        collect_startups()
    }

    fn collect_startups() -> Vec<StartupItem> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let mut out = Vec::new();
        let mut seen = HashSet::new();

        let cu_run = approved_map(&hkcu, "Run");
        let lm_run = approved_map(&hklm, "Run");
        let lm_run32 = approved_map(&hklm, "Run32");

        collect_run_key(&hkcu, "HKCU", RUN, 0, &cu_run, "当前用户 Run", &mut out, &mut seen);
        collect_run_key(&hklm, "HKLM", RUN, KEY_WOW64_64KEY, &lm_run, "本机 Run", &mut out, &mut seen);
        collect_run_key(&hklm, "HKLM", RUN32, 0, &lm_run32, "本机 Run (32 位)", &mut out, &mut seen);
        collect_run_key(&hkcu, "HKCU", RUN_ONCE, 0, &HashMap::new(), "当前用户 RunOnce（一次性）", &mut out, &mut seen);
        collect_run_key(&hklm, "HKLM", RUN_ONCE, 0, &HashMap::new(), "本机 RunOnce（一次性）", &mut out, &mut seen);

        let user_startup = std::env::var_os("APPDATA").map(|p| {
            PathBuf::from(p).join(r"Microsoft\Windows\Start Menu\Programs\Startup")
        });
        let common_startup = std::env::var_os("ProgramData").map(|p| {
            PathBuf::from(p).join(r"Microsoft\Windows\Start Menu\Programs\StartUp")
        });
        collect_startup_folder(user_startup, "当前用户启动文件夹", &approved_map(&hkcu, "StartupFolder"), &mut out);
        collect_startup_folder(common_startup, "所有用户启动文件夹", &approved_map(&hklm, "StartupFolder"), &mut out);

        // Modern / Store app startup tasks (Windows Settings > Apps > Startup).
        collect_startup_tasks(&hkcu, "HKCU", &approved_map(&hkcu, "StartupTask"), &mut out, &mut seen);
        collect_startup_tasks(&hklm, "HKLM", &approved_map(&hklm, "StartupTask"), &mut out, &mut seen);

        // Logon/Boot scheduled tasks — read-only listing from Task Scheduler XML files.
        collect_logon_scheduled_tasks(&mut out, &mut seen);

        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        out
    }

    fn collect_startup_tasks(
        root: &RegKey,
        root_label: &str,
        approved: &HashMap<String, bool>,
        out: &mut Vec<StartupItem>,
        seen: &mut HashSet<String>,
    ) {
        let path = format!(r"{APPROVED}\StartupTask");
        let Ok(key) = root.open_subkey_with_flags(&path, KEY_READ) else {
            return;
        };
        for (name, value) in key.enum_values().flatten() {
            let id = format!("startup_task::{root_label}::{name}").to_lowercase();
            if !seen.insert(id.clone()) {
                continue;
            }
            let enabled = approved
                .get(&name.to_lowercase())
                .copied()
                .unwrap_or_else(|| startup_approved_enabled(Some(&value.bytes)));
            let impact = estimate_startup_impact(&name, "", root_label.eq_ignore_ascii_case("HKLM")).to_string();
            out.push(StartupItem {
                id,
                name: name.clone(),
                command: format!(r"{root_label}\{APPROVED}\StartupTask::{name}"),
                location: format!(r"{root_label}\{APPROVED}\StartupTask"),
                enabled,
                impact,
                publisher: "应用启动任务".into(),
                can_toggle: true,
                source: "startup_task".into(),
            });
        }
    }

    fn xml_tag_text<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        let start = xml.find(&open)? + open.len();
        let end = xml[start..].find(&close)? + start;
        Some(xml[start..end].trim())
    }

    fn collect_logon_scheduled_tasks(out: &mut Vec<StartupItem>, seen: &mut HashSet<String>) {
        let roots = [
            std::env::var_os("SystemRoot")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
                .join("System32")
                .join("Tasks"),
        ];
        for root in roots {
            walk_task_dir(&root, "", out, seen);
        }
    }

    fn walk_task_dir(
        dir: &PathBuf,
        prefix: &str,
        out: &mut Vec<StartupItem>,
        seen: &mut HashSet<String>,
    ) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path();
            let task_path = if prefix.is_empty() {
                format!("\\{name}")
            } else {
                format!("{prefix}\\{name}")
            };
            if path.is_dir() {
                // Skip deep Microsoft maintenance trees to keep the list scannable, but still
                // include the first level so user-visible OEM tasks under Microsoft\* remain.
                if prefix.is_empty() && name.eq_ignore_ascii_case("Microsoft") {
                    walk_task_dir(&path, &task_path, out, seen);
                } else if !name.eq_ignore_ascii_case("Microsoft") {
                    walk_task_dir(&path, &task_path, out, seen);
                } else {
                    // Under \Microsoft\*, only walk one more level of non-Windows folders.
                    walk_task_dir_shallow(&path, &task_path, out, seen);
                }
                continue;
            }
            if !path.is_file() {
                continue;
            }
            let Ok(xml) = std::fs::read_to_string(&path) else {
                continue;
            };
            let lower = xml.to_ascii_lowercase();
            let is_logon = lower.contains("<logontrigger") || lower.contains("<boottrigger");
            if !is_logon {
                continue;
            }
            let enabled = !lower.contains("<enabled>false</enabled>");
            let command = xml_tag_text(&xml, "Command")
                .or_else(|| xml_tag_text(&xml, "Command"))
                .unwrap_or("")
                .to_string();
            let args = xml_tag_text(&xml, "Arguments").unwrap_or("").to_string();
            let full_cmd = if args.is_empty() {
                command.clone()
            } else {
                format!("{command} {args}")
            };
            let id = format!("scheduled_task::{task_path}").to_lowercase();
            if !seen.insert(id.clone()) {
                continue;
            }
            let display = name.clone();
            let impact = estimate_startup_impact(&display, &full_cmd, true).to_string();
            out.push(StartupItem {
                id,
                name: display,
                command: if full_cmd.is_empty() {
                    task_path.clone()
                } else {
                    full_cmd
                },
                location: format!("计划任务 {task_path}"),
                enabled,
                impact,
                publisher: "计划任务（只读）".into(),
                can_toggle: false,
                source: "scheduled_task".into(),
            });
        }
    }

    fn walk_task_dir_shallow(
        dir: &PathBuf,
        prefix: &str,
        out: &mut Vec<StartupItem>,
        seen: &mut HashSet<String>,
    ) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.eq_ignore_ascii_case("Windows") {
                continue;
            }
            let path = entry.path();
            let task_path = format!("{prefix}\\{name}");
            if path.is_dir() {
                walk_task_dir(&path, &task_path, out, seen);
            }
        }
    }

    fn wide_ptr_to_string(p: *const u16) -> String {
        if p.is_null() {
            return String::new();
        }
        let mut len = 0usize;
        unsafe {
            while *p.add(len) != 0 {
                len += 1;
            }
            OsString::from_wide(std::slice::from_raw_parts(p, len)).to_string_lossy().to_string()
        }
    }

    /// Enumerate Win32 services with live status through the Service Control Manager (read-only).
    fn scm_service_states() -> Option<Vec<(String, String, u32)>> {
        use windows_sys::Win32::System::Services::*;
        unsafe {
            let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_ENUMERATE_SERVICE);
            if scm.is_null() {
                return None;
            }
            let mut needed = 0u32;
            let mut returned = 0u32;
            let mut resume = 0u32;
            EnumServicesStatusExW(
                scm,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                std::ptr::null_mut(),
                0,
                &mut needed,
                &mut returned,
                &mut resume,
                std::ptr::null(),
            );
            let mut buf = vec![0u8; needed as usize + 4096];
            resume = 0;
            let ok = EnumServicesStatusExW(
                scm,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                buf.as_mut_ptr(),
                buf.len() as u32,
                &mut needed,
                &mut returned,
                &mut resume,
                std::ptr::null(),
            );
            CloseServiceHandle(scm);
            if ok == 0 {
                return None;
            }
            let items = buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW;
            let mut out = Vec::with_capacity(returned as usize);
            for i in 0..returned as usize {
                let item = &*items.add(i);
                out.push((
                    wide_ptr_to_string(item.lpServiceName),
                    wide_ptr_to_string(item.lpDisplayName),
                    item.ServiceStatusProcess.dwCurrentState,
                ));
            }
            Some(out)
        }
    }

    fn service_risk(name: &str) -> RiskLevel {
        const CRITICAL: &[&str] = &["rpcss", "dcomlaunch", "lsm", "samss", "winlogon", "eventlog", "plugplay", "power", "brokerinfrastructure", "coremessagingregistrar"];
        const HIGH: &[&str] = &["wuauserv", "windefend", "mpssvc", "bfe", "dnscache", "dhcp", "nsi", "lanmanworkstation", "schedule", "profsvc", "cryptsvc", "trustedinstaller"];
        let n = name.to_ascii_lowercase();
        if CRITICAL.contains(&n.as_str()) {
            RiskLevel::Critical
        } else if HIGH.contains(&n.as_str()) {
            RiskLevel::High
        } else {
            RiskLevel::Low
        }
    }

    fn collect_services() -> Vec<ServiceItem> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let services_key = hklm.open_subkey_with_flags(r"SYSTEM\CurrentControlSet\Services", KEY_READ).ok();
        let scm = scm_service_states();
        let mut out = Vec::new();
        let mut seen = HashSet::new();

        let reg_info = |name: &str| -> (Option<u32>, bool, Option<String>, Option<String>, Option<u32>) {
            let Some(root) = services_key.as_ref() else { return (None, false, None, None, None) };
            let Ok(k) = root.open_subkey_with_flags(name, KEY_READ) else { return (None, false, None, None, None) };
            (
                k.get_value::<u32, _>("Start").ok(),
                k.get_value::<u32, _>("DelayedAutostart").ok() == Some(1),
                k.get_value::<String, _>("DisplayName").ok(),
                k.get_value::<String, _>("Description").ok(),
                k.get_value::<u32, _>("Type").ok(),
            )
        };

        if let Some(list) = scm.as_ref() {
            for (name, display, state) in list {
                seen.insert(name.to_lowercase());
                let (start, delayed, reg_display, desc, _) = reg_info(name);
                let display_name = clean_display(Some(display.clone()), &clean_display(reg_display, name));
                out.push(ServiceItem {
                    risk_level: service_risk(name),
                    name: name.clone(),
                    display_name,
                    status: service_state_label(*state).into(),
                    start_type: start_type_label(start, delayed),
                    description_zh: clean_display(desc, ""),
                });
            }
        }

        // Registry fallback / supplement: Win32 services the SCM did not return.
        if let Some(root) = services_key.as_ref() {
            for name in root.enum_keys().flatten() {
                if seen.contains(&name.to_lowercase()) {
                    continue;
                }
                let (start, delayed, display, desc, ty) = reg_info(&name);
                let is_win32 = ty.map(|t| t & 0x30 != 0).unwrap_or(false);
                if !is_win32 {
                    continue;
                }
                out.push(ServiceItem {
                    risk_level: service_risk(&name),
                    display_name: clean_display(display, &name),
                    name,
                    status: if scm.is_some() { "未列出".into() } else { "状态未读取".into() },
                    start_type: start_type_label(start, delayed),
                    description_zh: clean_display(desc, ""),
                });
            }
        }
        out.sort_by(|a, b| a.display_name.to_lowercase().cmp(&b.display_name.to_lowercase()));
        out
    }

    fn collect_processes() -> Vec<ProcessItem> {
        let mut sys = System::new_all();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        // Process CPU usage needs two samples separated by the minimum interval.
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let mut processes: Vec<ProcessItem> = sys
            .processes()
            .iter()
            .map(|(pid, p)| ProcessItem {
                pid: pid.as_u32(),
                name: p.name().to_string_lossy().to_string(),
                cpu_percent: (p.cpu_usage() * 10.0).round() / 10.0,
                memory_mb: ((p.memory() as f64 / 1_048_576.0) * 10.0).round() / 10.0,
                status: match p.status() {
                    sysinfo::ProcessStatus::Run => "运行中".into(),
                    sysinfo::ProcessStatus::Sleep => "睡眠".into(),
                    other => format!("{other:?}"),
                },
            })
            .collect();
        processes.sort_by(|a, b| b.memory_mb.partial_cmp(&a.memory_mb).unwrap_or(std::cmp::Ordering::Equal));
        processes.truncate(25);
        processes
    }

    fn collect_apps() -> Vec<InstalledAppItem> {
        let sources: [(RegKey, &str, &str, u32); 4] = [
            (RegKey::predef(HKEY_LOCAL_MACHINE), r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", "HKLM", 0),
            (RegKey::predef(HKEY_LOCAL_MACHINE), r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", "HKLM32", KEY_WOW64_32KEY),
            (RegKey::predef(HKEY_LOCAL_MACHINE), r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall", "HKLM32", 0),
            (RegKey::predef(HKEY_CURRENT_USER), r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", "HKCU", 0),
        ];
        let mut out = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for (root, path, label, flags) in sources {
            let Ok(uninst) = root.open_subkey_with_flags(path, KEY_READ | flags) else { continue };
            for key_name in uninst.enum_keys().flatten() {
                let Ok(sub) = uninst.open_subkey_with_flags(&key_name, KEY_READ) else { continue };
                let Ok(display_name) = sub.get_value::<String, _>("DisplayName") else { continue };
                if display_name.trim().is_empty() {
                    continue;
                }
                let system_component = sub.get_value::<u32, _>("SystemComponent").ok();
                let release_type = sub.get_value::<String, _>("ReleaseType").ok();
                let parent = sub.get_value::<String, _>("ParentKeyName").ok();
                if is_hidden_uninstall_entry(system_component, release_type.as_deref(), parent.as_deref(), &display_name) {
                    continue;
                }
                let version = sub.get_value::<String, _>("DisplayVersion").unwrap_or_default();
                let dedupe = format!("{}|{}", display_name.trim().to_lowercase(), version.trim().to_lowercase());
                if !seen.insert(dedupe) {
                    continue;
                }
                out.push(InstalledAppItem {
                    id: format!("{label}::{key_name}"),
                    name: display_name,
                    publisher: sub.get_value::<String, _>("Publisher").unwrap_or_default(),
                    version,
                    install_date: sub.get_value::<String, _>("InstallDate").unwrap_or_default(),
                    size_mb: sub.get_value::<u32, _>("EstimatedSize").unwrap_or(0) as f64 / 1024.0,
                });
            }
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        out
    }

    fn setupapi_property(
        set: isize,
        data: &windows_sys::Win32::Devices::DeviceAndDriverInstallation::SP_DEVINFO_DATA,
        prop: u32,
    ) -> Option<String> {
        use windows_sys::Win32::Devices::DeviceAndDriverInstallation::SetupDiGetDeviceRegistryPropertyW;
        let mut buf = vec![0u8; 2048];
        let mut reg_type = 0u32;
        let mut required = 0u32;
        let ok = unsafe {
            SetupDiGetDeviceRegistryPropertyW(
                set,
                data,
                prop,
                &mut reg_type,
                buf.as_mut_ptr(),
                buf.len() as u32,
                &mut required,
            )
        };
        if ok == 0 {
            return None;
        }
        let u16s: Vec<u16> = buf
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .take_while(|c| *c != 0)
            .collect();
        let s = OsString::from_wide(&u16s).to_string_lossy().to_string();
        if s.trim().is_empty() { None } else { Some(s) }
    }

    /// Present devices and their driver package info via SetupAPI (read-only).
    fn collect_present_device_drivers() -> Vec<DriverItem> {
        use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
        let mut out = Vec::new();
        unsafe {
            let set = SetupDiGetClassDevsW(
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                DIGCF_ALLCLASSES | DIGCF_PRESENT,
            );
            if set == -1 {
                return out;
            }
            let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
            let mut index = 0u32;
            loop {
                let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
                data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
                if SetupDiEnumDeviceInfo(set, index, &mut data) == 0 {
                    break;
                }
                index += 1;
                let friendly = setupapi_property(set, &data, SPDRP_FRIENDLYNAME);
                let desc = setupapi_property(set, &data, SPDRP_DEVICEDESC);
                let Some(name) = friendly.or(desc) else { continue };
                let provider = setupapi_property(set, &data, SPDRP_MFG).unwrap_or_else(|| "未知".into());
                let class_name = setupapi_property(set, &data, SPDRP_CLASS).unwrap_or_else(|| "未知".into());
                let driver_key = setupapi_property(set, &data, SPDRP_DRIVER);
                let mut version = String::new();
                let mut drv_provider = None;
                if let Some(dk) = driver_key {
                    let path = format!(r"SYSTEM\CurrentControlSet\Control\Class\{dk}");
                    if let Ok(k) = hklm.open_subkey_with_flags(&path, KEY_READ) {
                        version = k.get_value::<String, _>("DriverVersion").unwrap_or_default();
                        drv_provider = k.get_value::<String, _>("ProviderName").ok();
                    }
                }
                let service = setupapi_property(set, &data, SPDRP_SERVICE);
                out.push(DriverItem {
                    name,
                    provider: drv_provider.unwrap_or(provider),
                    version: if version.is_empty() { "未知".into() } else { version },
                    class_name,
                    signed: false,
                    signature_zh: "未知".into(),
                    status: match service {
                        Some(s) => format!("设备驱动 · 服务 {s}"),
                        None => "设备驱动".into(),
                    },
                });
            }
            SetupDiDestroyDeviceInfoList(set);
        }
        out
    }

    /// Driver services registered in the Services key (kernel / file-system drivers).
    fn collect_driver_services() -> Vec<DriverItem> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let Ok(root) = hklm.open_subkey_with_flags(r"SYSTEM\CurrentControlSet\Services", KEY_READ) else {
            return Vec::new();
        };
        let mut states: BTreeMap<String, u32> = BTreeMap::new();
        // Driver runtime state via SCM, read-only.
        unsafe {
            use windows_sys::Win32::System::Services::*;
            let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_ENUMERATE_SERVICE);
            if !scm.is_null() {
                let mut needed = 0u32;
                let mut returned = 0u32;
                let mut resume = 0u32;
                EnumServicesStatusExW(scm, SC_ENUM_PROCESS_INFO, SERVICE_DRIVER, SERVICE_STATE_ALL, std::ptr::null_mut(), 0, &mut needed, &mut returned, &mut resume, std::ptr::null());
                let mut buf = vec![0u8; needed as usize + 4096];
                resume = 0;
                if EnumServicesStatusExW(scm, SC_ENUM_PROCESS_INFO, SERVICE_DRIVER, SERVICE_STATE_ALL, buf.as_mut_ptr(), buf.len() as u32, &mut needed, &mut returned, &mut resume, std::ptr::null()) != 0 {
                    let items = buf.as_ptr() as *const ENUM_SERVICE_STATUS_PROCESSW;
                    for i in 0..returned as usize {
                        let item = &*items.add(i);
                        states.insert(wide_ptr_to_string(item.lpServiceName).to_lowercase(), item.ServiceStatusProcess.dwCurrentState);
                    }
                }
                CloseServiceHandle(scm);
            }
        }
        let mut out = Vec::new();
        for name in root.enum_keys().flatten() {
            let Ok(k) = root.open_subkey_with_flags(&name, KEY_READ) else { continue };
            let ty = k.get_value::<u32, _>("Type").unwrap_or(0);
            if !is_driver_type(ty) {
                continue;
            }
            let display = clean_display(k.get_value::<String, _>("DisplayName").ok(), &name);
            let image = k.get_value::<String, _>("ImagePath").unwrap_or_default();
            let start = k.get_value::<u32, _>("Start").ok();
            let state = states
                .get(&name.to_lowercase())
                .map(|s| service_state_label(*s).to_string())
                .unwrap_or_else(|| "状态未读取".into());
            out.push(DriverItem {
                name: if display == name { name.clone() } else { format!("{display} ({name})") },
                provider: "未知".into(),
                version: "未知".into(),
                class_name: driver_type_label(ty).into(),
                signed: false,
                signature_zh: "未知".into(),
                status: format!("{state} · 启动类型 {}{}", start_type_label(start, false), if image.is_empty() { String::new() } else { format!(" · {image}") }),
            });
        }
        out
    }

    fn collect_drivers() -> Vec<DriverItem> {
        let mut out = collect_present_device_drivers();
        // Kernel drivers not bound to a present device still matter; append driver services
        // whose service name is not already shown.
        let shown: HashSet<String> = out
            .iter()
            .filter_map(|d| d.status.strip_prefix("设备驱动 · 服务 ").map(|s| s.to_lowercase()))
            .collect();
        for d in collect_driver_services() {
            let svc = d
                .name
                .rsplit_once('(')
                .map(|(_, s)| s.trim_end_matches(')').to_lowercase())
                .unwrap_or_else(|| d.name.to_lowercase());
            if !shown.contains(&svc) {
                out.push(d);
            }
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        out
    }

    pub fn collect_advanced_snapshot() -> AdvancedSnapshot {
        AdvancedSnapshot {
            startups: collect_startups(),
            services: collect_services(),
            processes: collect_processes(),
            apps: collect_apps(),
            drivers: collect_drivers(),
            provider_mode: ProviderMode::WindowsNative,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_approved_decoding() {
        assert!(startup_approved_enabled(None));
        assert!(startup_approved_enabled(Some(&[])));
        assert!(startup_approved_enabled(Some(&[0x02, 0, 0, 0])));
        assert!(startup_approved_enabled(Some(&[0x06, 0, 0, 0])));
        assert!(!startup_approved_enabled(Some(&[0x03, 0, 0, 0])));
        assert!(!startup_approved_enabled(Some(&[0x07, 0, 0, 0])));
    }

    #[test]
    fn start_type_labels() {
        assert_eq!(start_type_label(Some(2), false), "自动");
        assert_eq!(start_type_label(Some(2), true), "自动（延迟启动）");
        assert_eq!(start_type_label(Some(3), false), "手动");
        assert_eq!(start_type_label(Some(4), false), "禁用");
        assert_eq!(start_type_label(None, false), "未知");
    }

    #[test]
    fn driver_types() {
        assert!(is_driver_type(1));
        assert!(is_driver_type(2));
        assert!(!is_driver_type(0x10));
        assert!(!is_driver_type(0x20));
        assert!(!is_driver_type(0x110));
    }

    #[test]
    fn hidden_uninstall_entries() {
        assert!(is_hidden_uninstall_entry(Some(1), None, None, "Something"));
        assert!(is_hidden_uninstall_entry(None, Some("Security Update"), None, "Update for X"));
        assert!(is_hidden_uninstall_entry(None, None, Some("Parent"), "Child"));
        assert!(is_hidden_uninstall_entry(None, None, None, "KB5034123"));
        assert!(!is_hidden_uninstall_entry(None, None, None, "7-Zip 24.08"));
        assert!(!is_hidden_uninstall_entry(Some(0), None, None, "Krita"));
    }

    #[test]
    fn indirect_display_names_fall_back() {
        assert_eq!(clean_display(Some("@x.dll,-1".into()), "svc"), "svc");
        assert_eq!(clean_display(Some("Windows Update".into()), "svc"), "Windows Update");
    }
}
