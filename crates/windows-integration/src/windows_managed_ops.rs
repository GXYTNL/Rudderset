//! Managed Windows operations that must not be Software\Rudderset breadcrumbs.
//! Included only on Windows.

use new_settings_domain::DomainError;
use std::ptr;

fn wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn from_wide(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

fn run_powershell(script: &str) -> Result<String, DomainError> {
    let output = crate::hidden_command("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .output()
        .map_err(|e| DomainError::ProviderError(format!("启动 powershell 失败: {e}")))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        let detail = if !stderr.is_empty() {
            stderr
        } else if !stdout.is_empty() {
            stdout
        } else {
            format!("exit={:?}", output.status.code())
        };
        return Err(DomainError::ProviderError(format!(
            "PowerShell 失败: {detail}"
        )));
    }
    Ok(if stdout.is_empty() { stderr } else { stdout })
}

fn validate_host_or_ip(raw: &str) -> Result<String, DomainError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(DomainError::ValidationFailed(
            "请输入打印机 IP 或主机名".into(),
        ));
    }
    if s.len() > 128 {
        return Err(DomainError::ValidationFailed("主机名过长".into()));
    }
    if !s
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == ':')
    {
        return Err(DomainError::ValidationFailed(
            "主机名仅允许字母数字、点、冒号与连字符".into(),
        ));
    }
    Ok(s.to_string())
}

pub fn installed_apps_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let mut names: Vec<String> = Vec::new();
    let mut push_hive = |root: RegKey, path: &str| {
        if let Ok(uninst) = root.open_subkey(path) {
            for key_name in uninst.enum_keys().flatten() {
                if let Ok(sub) = uninst.open_subkey(&key_name) {
                    if let Ok(display) = sub.get_value::<String, _>("DisplayName") {
                        let display = display.trim();
                        if !display.is_empty() {
                            names.push(display.to_string());
                        }
                    }
                }
            }
        }
    };
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    push_hive(hklm, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall");
    push_hive(
        RegKey::predef(HKEY_LOCAL_MACHINE),
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    );
    push_hive(hkcu, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall");
    names.sort();
    names.dedup();
    if names.is_empty() {
        "installed_apps: none".into()
    } else {
        let shown: Vec<&str> = names.iter().take(60).map(|s| s.as_str()).collect();
        format!("installed_apps ({}): {}", names.len(), shown.join(" || "))
    }
}

pub fn system_restore_summary() -> String {
    match run_powershell(
        "Get-ComputerRestorePoint | Sort-Object CreationTime -Descending | Select-Object -First 8 | ForEach-Object { \"$($_.SequenceNumber)|$($_.CreationTime.ToString('s'))|$($_.Description)\" } | Out-String",
    ) {
        Ok(s) if !s.trim().is_empty() => format!("restore_points:\n{}", s.trim()),
        Ok(_) => "restore_points: none_or_unavailable".into(),
        Err(e) => format!("restore_points: query_failed ({e})"),
    }
}

pub fn system_restore_create() -> Result<String, DomainError> {
    let before =
        run_powershell("(Get-ComputerRestorePoint | Measure-Object).Count")
            .unwrap_or_else(|_| "0".into());
    let desc = format!("Rudderset {}", chrono::Utc::now().format("%Y-%m-%d %H:%M"));
    let script = format!(
        "$ErrorActionPreference='Stop'; Checkpoint-Computer -Description '{}' -RestorePointType MODIFY_SETTINGS; Get-ComputerRestorePoint | Sort-Object CreationTime -Descending | Select-Object -First 3 | ForEach-Object {{ \"$($_.SequenceNumber)|$($_.CreationTime.ToString('s'))|$($_.Description)\" }} | Out-String",
        desc.replace('\'', "''")
    );
    let out = run_powershell(&script)?;
    let after = run_powershell("(Get-ComputerRestorePoint | Measure-Object).Count")
        .unwrap_or_else(|_| before.clone());
    if after.trim() == before.trim() && !out.to_lowercase().contains("rudderset") {
        return Err(DomainError::ProviderError(format!(
            "已请求创建还原点，但未观察到新还原点（常见原因：24 小时频率限制或缺少管理员权限）。查询输出: {}",
            out.chars().take(240).collect::<String>()
        )));
    }
    Ok(format!(
        "created; before={}; after={}; latest:\n{}",
        before.trim(),
        after.trim(),
        out.trim()
    ))
}

pub fn apply_system_restore_command(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    if c.is_empty()
        || c.eq_ignore_ascii_case("idle")
        || c.eq_ignore_ascii_case("list")
        || c.eq_ignore_ascii_case("refresh")
    {
        return Ok(system_restore_summary());
    }
    if c.eq_ignore_ascii_case("create") || c.eq_ignore_ascii_case("create_restore_point") {
        return system_restore_create();
    }
    if c.starts_with("restore_to:") {
        return Err(DomainError::OperationNotPermitted(
            "system.system_restore".into(),
            "回滚到历史还原点保持门禁，本构建不自动执行".into(),
        ));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知系统还原命令 '{}'（支持: list|refresh|create；restore_to: 保持门禁）",
        c
    )))
}

fn device_instance_id(
    set: windows_sys::Win32::Devices::DeviceAndDriverInstallation::HDEVINFO,
    data: &windows_sys::Win32::Devices::DeviceAndDriverInstallation::SP_DEVINFO_DATA,
) -> String {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::SetupDiGetDeviceInstanceIdW;
    let mut buf = vec![0u16; 512];
    let ok = unsafe {
        SetupDiGetDeviceInstanceIdW(set, data, buf.as_mut_ptr(), buf.len() as u32, ptr::null_mut())
    };
    if ok == 0 {
        return String::new();
    }
    from_wide(&buf)
}

fn device_friendly_name(
    set: windows_sys::Win32::Devices::DeviceAndDriverInstallation::HDEVINFO,
    data: &mut windows_sys::Win32::Devices::DeviceAndDriverInstallation::SP_DEVINFO_DATA,
) -> String {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        SetupDiGetDeviceRegistryPropertyW, SPDRP_DEVICEDESC, SPDRP_FRIENDLYNAME,
    };
    let mut name_buf = vec![0u16; 512];
    let mut reg_type = 0u32;
    let mut required = 0u32;
    let mut ok = unsafe {
        SetupDiGetDeviceRegistryPropertyW(
            set,
            data,
            SPDRP_FRIENDLYNAME,
            &mut reg_type,
            name_buf.as_mut_ptr() as *mut u8,
            (name_buf.len() * 2) as u32,
            &mut required,
        )
    };
    if ok == 0 {
        ok = unsafe {
            SetupDiGetDeviceRegistryPropertyW(
                set,
                data,
                SPDRP_DEVICEDESC,
                &mut reg_type,
                name_buf.as_mut_ptr() as *mut u8,
                (name_buf.len() * 2) as u32,
                &mut required,
            )
        };
    }
    if ok != 0 {
        from_wide(&name_buf)
    } else {
        format!("dev-{}", data.DevInst)
    }
}

/// List present PnP devices as enabled|name|instanceId. Caps at limit.
pub fn pnp_devices_summary(limit: usize) -> String {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_DevNode_Status, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
        SetupDiGetClassDevsW, CM_PROB_DISABLED, CR_SUCCESS, DIGCF_ALLCLASSES, DIGCF_PRESENT,
        SP_DEVINFO_DATA,
    };
    let mut rows = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsW(
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_ALLCLASSES,
        );
        if set == -1 || set == 0 {
            return "devices: enum_failed".into();
        }
        let mut index = 0u32;
        let mut counted = 0usize;
        loop {
            if counted >= limit {
                break;
            }
            let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
            data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, index, &mut data) == 0 {
                break;
            }
            index += 1;
            let id = device_instance_id(set, &data);
            if id.is_empty() {
                continue;
            }
            let name = device_friendly_name(set, &mut data);
            let mut status = 0u32;
            let mut problem = 0u32;
            let cr = CM_Get_DevNode_Status(&mut status, &mut problem, data.DevInst, 0);
            let enabled = !(cr == CR_SUCCESS && problem == CM_PROB_DISABLED);
            let tag = if enabled { "on" } else { "off" };
            rows.push(format!("{tag}|{name}|{id}"));
            counted += 1;
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    if rows.is_empty() {
        "devices: none".into()
    } else {
        format!("devices ({}): {}", rows.len(), rows.join(" || "))
    }
}

pub fn device_manager_summary() -> String {
    pnp_devices_summary(50)
}

pub fn connected_devices_summary() -> String {
    pnp_devices_summary(30)
}

fn locate_devinst(instance_id: &str) -> Result<u32, DomainError> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{CM_Locate_DevNodeW, CR_SUCCESS};
    let w = wide(instance_id);
    let mut devinst = 0u32;
    let cr = unsafe { CM_Locate_DevNodeW(&mut devinst, w.as_ptr(), 0) };
    if cr != CR_SUCCESS {
        return Err(DomainError::ProviderError(format!(
            "CM_Locate_DevNodeW 失败 CONFIGRET={cr} id={instance_id}"
        )));
    }
    Ok(devinst)
}

fn device_is_enabled(devinst: u32) -> bool {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_DevNode_Status, CM_PROB_DISABLED, CR_SUCCESS,
    };
    let mut status = 0u32;
    let mut problem = 0u32;
    let cr = unsafe { CM_Get_DevNode_Status(&mut status, &mut problem, devinst, 0) };
    !(cr == CR_SUCCESS && problem == CM_PROB_DISABLED)
}

pub fn device_manager_apply(cmd: &str) -> Result<String, DomainError> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Disable_DevNode, CM_Enable_DevNode, CM_DISABLE_PERSIST, CR_SUCCESS,
    };
    let c = cmd.trim();
    if c.is_empty()
        || c.eq_ignore_ascii_case("refresh")
        || c.eq_ignore_ascii_case("list")
        || c.eq_ignore_ascii_case("idle")
    {
        return Ok(device_manager_summary());
    }
    if c.eq_ignore_ascii_case("disable_selected") || c.eq_ignore_ascii_case("enable_selected") {
        return Err(DomainError::ValidationFailed(
            "请改用 disable:<实例ID> 或 enable:<实例ID>（先 refresh 查看列表）".into(),
        ));
    }
    let (enable, id) = if let Some(rest) = c.strip_prefix("enable:") {
        (true, rest.trim())
    } else if let Some(rest) = c.strip_prefix("disable:") {
        (false, rest.trim())
    } else {
        return Err(DomainError::ValidationFailed(format!(
            "未知设备管理命令 '{c}'（支持: refresh|enable:<实例ID>|disable:<实例ID>）"
        )));
    };
    if id.is_empty() {
        return Err(DomainError::ValidationFailed("设备实例 ID 不能为空".into()));
    }
    let devinst = locate_devinst(id)?;
    let before = device_is_enabled(devinst);
    if before == enable {
        return Ok(format!(
            "noop; already_{}; {}",
            if enable { "enabled" } else { "disabled" },
            device_manager_summary()
        ));
    }
    let cr = unsafe {
        if enable {
            CM_Enable_DevNode(devinst, 0)
        } else {
            CM_Disable_DevNode(devinst, CM_DISABLE_PERSIST)
        }
    };
    if cr != CR_SUCCESS {
        return Err(DomainError::ProviderError(format!(
            "设备节点切换失败 CONFIGRET={cr}（通常需要管理员权限） id={id}"
        )));
    }
    let after = device_is_enabled(devinst);
    if after != enable {
        return Err(DomainError::ProviderError(format!(
            "已请求{}设备，但状态未变化 id={id}",
            if enable { "启用" } else { "禁用" }
        )));
    }
    Ok(format!(
        "ok; {} -> {}; {}",
        if before { "on" } else { "off" },
        if after { "on" } else { "off" },
        device_manager_summary()
    ))
}

pub fn printer_add_by_ip(target: &str) -> Result<String, DomainError> {
    let host = validate_host_or_ip(target)?;
    let port_name = format!("IP_{}", host.replace(['.', ':'], "_"));
    let printer_name = format!("TCP_{}", host.replace(['.', ':'], "_"));
    let script = format!(
        "$ErrorActionPreference='Stop'; $port='{port}'; $host='{host}'; $name='{pname}'; if (-not (Get-PrinterPort -Name $port -ErrorAction SilentlyContinue)) {{ Add-PrinterPort -Name $port -PrinterHostAddress $host }}; $driver = $null; foreach ($d in @('Microsoft IPP Class Driver','Generic / Text Only','Microsoft Print To PDF')) {{ if (Get-PrinterDriver -Name $d -ErrorAction SilentlyContinue) {{ $driver=$d; break }} }}; if (-not $driver) {{ throw '未找到可用打印机驱动（Microsoft IPP Class Driver / Generic / Text Only）' }}; if (-not (Get-Printer -Name $name -ErrorAction SilentlyContinue)) {{ Add-Printer -Name $name -DriverName $driver -PortName $port }}; Get-Printer -Name $name | Select-Object Name,DriverName,PortName,Shared | Format-List | Out-String",
        port = port_name.replace('\'', "''"),
        host = host.replace('\'', "''"),
        pname = printer_name.replace('\'', "''"),
    );
    let out = run_powershell(&script)?;
    let summary = crate::windows_endpoints::printers_summary();
    if !summary.contains(&printer_name) && !summary.to_lowercase().contains(&host.to_lowercase()) {
        return Err(DomainError::ProviderError(format!(
            "PowerShell 声称已添加打印机，但 EnumPrinters 未看到 '{printer_name}'. ps={}; enum={summary}",
            out.chars().take(200).collect::<String>()
        )));
    }
    Ok(format!("added {printer_name}; {out}"))
}

pub fn data_usage_summary() -> String {
    use sysinfo::Networks;
    let networks = Networks::new_with_refreshed_list();
    let mut parts = Vec::new();
    let mut total_rx = 0u64;
    let mut total_tx = 0u64;
    for (name, data) in networks.iter() {
        let rx = data.total_received();
        let tx = data.total_transmitted();
        total_rx += rx;
        total_tx += tx;
        parts.push(format!(
            "{} rx={:.1}MB tx={:.1}MB",
            name,
            rx as f64 / 1_048_576.0,
            tx as f64 / 1_048_576.0
        ));
    }
    if parts.is_empty() {
        "data_usage: no_adapters (session counters since boot; not billing-cycle)".into()
    } else {
        format!(
            "data_usage session_total rx={:.1}MB tx={:.1}MB | {} (not billing-cycle)",
            total_rx as f64 / 1_048_576.0,
            total_tx as f64 / 1_048_576.0,
            parts.into_iter().take(12).collect::<Vec<_>>().join(" || ")
        )
    }
}

pub fn language_features_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let preferred = hkcu
        .open_subkey(r"Control Panel\Desktop")
        .ok()
        .and_then(|k| k.get_value::<String, _>("PreferredUILanguages").ok())
        .unwrap_or_default();
    let mut langs = Vec::new();
    if let Ok(profile) = hkcu.open_subkey(r"Control Panel\International\User Profile") {
        if let Ok(list) = profile.get_value::<String, _>("Languages") {
            for part in list.split([';', ',', ' ']) {
                let p = part.trim();
                if !p.is_empty() {
                    langs.push(p.to_string());
                }
            }
        }
        for sub in profile.enum_keys().flatten().take(20) {
            langs.push(sub);
        }
    }
    langs.sort();
    langs.dedup();
    format!(
        "languages preferredUI='{}' installed=[{}]",
        preferred,
        langs.join(", ")
    )
}

pub fn taskbar_overflow_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(root) = hkcu.open_subkey(r"Control Panel\NotifyIconSettings") else {
        return "tray_icons: NotifyIconSettings unavailable".into();
    };
    let mut total = 0u32;
    let mut promoted = 0u32;
    let mut samples = Vec::new();
    for key_name in root.enum_keys().flatten().take(80) {
        total += 1;
        if let Ok(sub) = root.open_subkey(&key_name) {
            let is_promoted = sub.get_value::<u32, _>("IsPromoted").unwrap_or(0) != 0;
            if is_promoted {
                promoted += 1;
            }
            let exe = sub
                .get_value::<String, _>("ExecutablePath")
                .unwrap_or_else(|_| key_name.clone());
            let short = std::path::Path::new(&exe).file_name().and_then(|s| s.to_str()).unwrap_or(&exe);
            if samples.len() < 16 {
                samples.push(format!(
                    "{}|{}|{}",
                    if is_promoted { "pin" } else { "overflow" },
                    short,
                    key_name
                ));
            }
        }
    }
    format!(
        "tray_icons total={total} promoted={promoted} | {}",
        samples.join(" || ")
    )
}

pub fn phone_link_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut found = Vec::new();
    let paths = [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications",
        r"SOFTWARE\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\PackageRepository\Packages",
    ];
    for path in paths {
        if let Ok(root) = hklm.open_subkey(path) {
            for name in root.enum_keys().flatten().take(400) {
                let lower = name.to_lowercase();
                if lower.contains("phoneexperiencehost")
                    || lower.contains("yourphone")
                    || lower.contains("microsoft.yourphone")
                {
                    found.push(name);
                    break;
                }
            }
        }
        if !found.is_empty() {
            break;
        }
    }
    let exe_guess = std::path::Path::new(r"C:\Program Files\WindowsApps");
    let path_note = if exe_guess.exists() {
        "WindowsApps_present"
    } else {
        "WindowsApps_missing"
    };
    if found.is_empty() {
        format!("phone_link: not_detected ({path_note}); pairing remains system page")
    } else {
        format!(
            "phone_link: package_detected={} ({path_note}); pairing/linking remains system page",
            found.join(",")
        )
    }
}

pub fn signin_options_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let ngc_path = std::path::Path::new(
        r"C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\Ngc",
    );
    let pin_folder = if ngc_path.exists() {
        "ngc_folder=present"
    } else {
        "ngc_folder=absent"
    };
    let hello_face = hklm
        .open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\WinBio\Service\Face")
        .is_ok();
    let hello_fp = hklm
        .open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\WinBio\Service\Fingerprint")
        .is_ok();
    format!(
        "signin_options: {pin_folder}; face_bio_key={hello_face}; fingerprint_bio_key={hello_fp}; enroll/change requires system security UI"
    )
}

pub fn windows_backup_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let onedrive = hkcu
        .open_subkey(r"Software\Microsoft\OneDrive")
        .ok()
        .and_then(|k| k.get_value::<String, _>("UserFolder").ok())
        .unwrap_or_default();
    let backup = hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\WindowsBackup")
        .is_ok();
    format!(
        "windows_backup: onedrive_folder='{onedrive}'; windows_backup_key={backup}; manage remains system backup page"
    )
}

pub fn voice_access_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut hit = false;
    if let Ok(root) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications") {
        for name in root.enum_keys().flatten().take(500) {
            let l = name.to_lowercase();
            if l.contains("voiceaccess") || (l.contains("speech") && l.contains("onecore")) {
                hit = true;
                break;
            }
        }
    }
    format!("voice_access: package_hint={hit}; install/first-run remains system speech page")
}

pub fn eye_control_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut hit = false;
    if let Ok(root) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Applications") {
        for name in root.enum_keys().flatten().take(500) {
            if name.to_lowercase().contains("eyecontrol") {
                hit = true;
                break;
            }
        }
    }
    format!("eye_control: package_hint={hit}; hardware setup remains system eye-control page")
}

pub fn voice_access_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim().to_ascii_lowercase();
    if c.is_empty() || c == "refresh" || c == "list" || c == "idle" {
        return Ok(voice_access_summary());
    }
    if c == "start" || c == "launch" || c == "open" {
        return launch_accessibility_tool(
            "voice_access",
            &[
                r"C:\Windows\System32\VoiceAccess.exe",
                r"C:\Windows\VoiceAccess.exe",
            ],
            &["voiceaccess"],
        );
    }
    Err(DomainError::ValidationFailed(format!(
        "未知语音访问命令 '{cmd}'（支持 refresh / start）"
    )))
}

pub fn eye_control_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim().to_ascii_lowercase();
    if c.is_empty() || c == "refresh" || c == "list" || c == "idle" {
        return Ok(eye_control_summary());
    }
    if c == "start" || c == "launch" || c == "open" {
        return launch_accessibility_tool(
            "eye_control",
            &[
                r"C:\Windows\System32\EyeControl.exe",
                r"C:\Windows\System32\EyeGaze.exe",
            ],
            &["eyecontrol"],
        );
    }
    Err(DomainError::ValidationFailed(format!(
        "未知眼球控制命令 '{cmd}'（支持 refresh / start）"
    )))
}

fn launch_accessibility_tool(
    label: &str,
    candidates: &[&str],
    appx_needles: &[&str],
) -> Result<String, DomainError> {
    for path in candidates {
        if std::path::Path::new(path).is_file() {
            crate::hidden_command(path)
                .spawn()
                .map_err(|e| DomainError::ProviderError(format!("启动 {label} 失败: {e}")))?;
            return Ok(format!("started {label} via {path}"));
        }
    }
    // Search Appx install folders for a matching exe name.
    let roots = [
        r"C:\Program Files\WindowsApps",
        r"C:\Windows\SystemApps",
    ];
    for root in roots {
        let root_path = std::path::Path::new(root);
        if !root_path.is_dir() {
            continue;
        }
        if let Ok(entries) = std::fs::read_dir(root_path) {
            for entry in entries.flatten().take(400) {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if !appx_needles.iter().any(|n| name.contains(n)) {
                    continue;
                }
                if let Ok(files) = std::fs::read_dir(entry.path()) {
                    for f in files.flatten().take(80) {
                        let fname = f.file_name().to_string_lossy().to_lowercase();
                        if fname.ends_with(".exe")
                            && appx_needles.iter().any(|n| fname.contains(n))
                        {
                            let p = f.path();
                            crate::hidden_command(&p).spawn().map_err(|e| {
                                DomainError::ProviderError(format!(
                                    "启动 {label} 失败: {e}"
                                ))
                            })?;
                            return Ok(format!("started {label} via {}", p.display()));
                        }
                    }
                }
            }
        }
    }
    Err(DomainError::ProviderError(format!(
        "{label} 可执行文件未找到；请先在系统辅助功能页安装/启用对应功能。summary={}",
        if label == "voice_access" {
            voice_access_summary()
        } else {
            eye_control_summary()
        }
    )))
}

#[cfg(test)]
mod brightness_honesty_tests {
    #[test]
    fn cabc_summary_mentions_oem_not_native_write() {
        let s = super::cabc_brightness_summary();
        assert!(
            s.contains("cabc") || s.contains("OEM") || s.contains("oem") || s.contains("content"),
            "cabc summary should identify content/OEM probe: {s}"
        );
        assert!(
            s.contains("content_cabc") || s.contains("oem_specific") || s.contains("feature_test"),
            "cabc summary must not pretend to be a verified Native write API: {s}"
        );
    }

    #[test]
    fn adaptive_summary_labels_sensor_not_content() {
        let s = super::adaptive_brightness_summary();
        assert!(
            s.contains("adaptive_brightness") || s.contains("Enabled") || s.contains("key_missing"),
            "adaptive summary should talk about AdaptiveBrightness: {s}"
        );
        assert!(
            s.contains("sensor_adaptive_not_content_cabc")
                || s.contains("cabc=oem_specific")
                || s.contains("note=sensor"),
            "adaptive summary must distinguish sensor vs content CABC: {s}"
        );
    }
}



#[link(name = "dnsapi")]
extern "system" {
    fn DnsFlushResolverCache() -> i32;
}

/// Flush the Windows DNS resolver cache. Failure is returned, never reported as success.
pub fn flush_dns_cache(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    if !(c.eq_ignore_ascii_case("flush") || c.eq_ignore_ascii_case("flush_dns")) {
        return Err(DomainError::ValidationFailed(format!(
            "未知 DNS 命令 '{c}'（支持: flush）"
        )));
    }
    let ok = unsafe { DnsFlushResolverCache() };
    if ok == 0 {
        let code = std::io::Error::last_os_error();
        return Err(DomainError::ProviderError(format!(
            "DnsFlushResolverCache 失败: {code}"
        )));
    }
    Ok("dns_cache: flushed".into())
}

fn explorer_running() -> bool {
    let output = crate::hidden_command("tasklist")
        .args(["/FI", "IMAGENAME eq explorer.exe", "/FO", "CSV", "/NH"])
        .output();
    match output {
        Ok(o) => {
            let text = String::from_utf8_lossy(&o.stdout).to_ascii_lowercase();
            text.contains("explorer.exe")
        }
        Err(_) => false,
    }
}

fn taskkill_explorer(force: bool) -> Result<(), DomainError> {
    let mut cmd = crate::hidden_command("taskkill");
    cmd.args(["/IM", "explorer.exe"]);
    if let Ok(user) = std::env::var("USERNAME") {
        if !user.trim().is_empty() {
            cmd.args(["/FI", &format!("USERNAME eq {}", user.trim())]);
        }
    }
    if force {
        cmd.arg("/F");
    }
    let output = cmd
        .output()
        .map_err(|e| DomainError::ProviderError(format!("启动 taskkill 失败: {e}")))?;
    if !output.status.success() && explorer_running() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let detail = if !stderr.is_empty() { stderr } else { stdout };
        return Err(DomainError::ProviderError(format!(
            "结束 explorer.exe 失败: {detail}"
        )));
    }
    Ok(())
}

/// Restart the current user's Explorer shell, then verify explorer.exe is running again.
pub fn restart_explorer(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    if !c.eq_ignore_ascii_case("restart") {
        return Err(DomainError::ValidationFailed(format!(
            "未知 Explorer 命令 '{c}'（支持: restart）"
        )));
    }
    if explorer_running() {
        let _ = taskkill_explorer(false);
        for _ in 0..20 {
            if !explorer_running() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
        if explorer_running() {
            taskkill_explorer(true)?;
            for _ in 0..20 {
                if !explorer_running() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
        }
        if explorer_running() {
            return Err(DomainError::ProviderError(
                "explorer.exe 仍在运行，未重启".into(),
            ));
        }
    }
    if !explorer_running() {
        crate::hidden_command("explorer.exe")
            .spawn()
            .map_err(|e| DomainError::ProviderError(format!("启动 explorer.exe 失败: {e}")))?;
    }
    for _ in 0..30 {
        if explorer_running() {
            return Ok("explorer: restarted".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(150));
    }
    Err(DomainError::ProviderError(
        "已尝试重启 Explorer，但随后没有检测到 explorer.exe".into(),
    ))
}

/// Language-independent firewall groups (resource DLL ids).
const FW_GROUP_NETWORK_DISCOVERY: &str = "@FirewallAPI.dll,-32752";
const FW_GROUP_FILE_PRINTER_SHARING: &str = "@FirewallAPI.dll,-28502";

fn firewall_group_enabled(group: &str) -> Result<bool, DomainError> {
    let script = format!(
        "$g = '{}'; $r = Get-NetFirewallRule -Group $g -ErrorAction SilentlyContinue | Select-Object -First 1; if (-not $r) {{ 'missing' }} else {{ [string]$r.Enabled }}",
        group.replace('\'', "''")
    );
    let out = run_powershell(&script)?.trim().to_ascii_lowercase();
    if out == "missing" || out.is_empty() {
        return Err(DomainError::ProviderError(format!(
            "找不到防火墙规则组 {group}"
        )));
    }
    Ok(out == "true" || out == "1")
}

fn set_firewall_group_enabled(group: &str, enabled: bool) -> Result<(), DomainError> {
    let en = if enabled { "True" } else { "False" };
    let script = format!(
        "$g = '{}'; Get-NetFirewallRule -Group $g -ErrorAction Stop | Set-NetFirewallRule -Enabled {en} -ErrorAction Stop; 'ok'",
        group.replace('\'', "''")
    );
    let _ = run_powershell(&script)?;
    Ok(())
}

/// Password-protected sharing via LSA + LanmanServer (matches Advanced sharing UI).
/// ON  => EveryoneIncludesAnonymous=0, RestrictNullSessAccess=1
/// OFF => EveryoneIncludesAnonymous=1, RestrictNullSessAccess=0
fn password_protected_sharing_on() -> Result<bool, DomainError> {
    let script = r#"
$eia = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Lsa' -Name EveryoneIncludesAnonymous -ErrorAction SilentlyContinue).EveryoneIncludesAnonymous
$rns = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters' -Name RestrictNullSessAccess -ErrorAction SilentlyContinue).RestrictNullSessAccess
if ($null -eq $eia) { $eia = 0 }
if ($null -eq $rns) { $rns = 1 }
# Password-protected sharing ON when anonymous is NOT included and null sessions are restricted.
if ([int]$eia -eq 0 -and [int]$rns -ne 0) { 'on' } else { 'off' }
"#;
    let out = run_powershell(script)?.trim().to_ascii_lowercase();
    if out == "on" {
        Ok(true)
    } else if out == "off" {
        Ok(false)
    } else {
        Err(DomainError::ProviderError(format!(
            "无法读取密码保护共享状态: {out}"
        )))
    }
}

fn set_password_protected_sharing(want_on: bool) -> Result<(), DomainError> {
    // want_on=true => require passwords (default secure)
    let (eia, rns) = if want_on { (0u32, 1u32) } else { (1u32, 0u32) };
    let script = format!(
        r#"
New-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Lsa' -Name EveryoneIncludesAnonymous -PropertyType DWord -Value {eia} -Force | Out-Null
Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\Lsa' -Name EveryoneIncludesAnonymous -Value {eia}
New-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters' -Name RestrictNullSessAccess -PropertyType DWord -Value {rns} -Force | Out-Null
Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\LanmanServer\Parameters' -Name RestrictNullSessAccess -Value {rns}
'ok'
"#
    );
    let _ = run_powershell(&script)?;
    Ok(())
}

/// Public folder sharing via ISharingConfigurationManager (DEFSHAREID_PUBLIC).
/// Same COM surface the Advanced sharing UI uses for Public folders.
fn public_folder_sharing_state() -> Result<String, DomainError> {
    let script = r#"
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class RuddersetShareCfg {
  [ComImport, Guid("B4CD448A-9C86-4466-9201-2E62105B87AE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
  interface ISharingConfigurationManager {
    void CreateShare(int dsid, int role);
    void DeleteShare(int dsid);
    [PreserveSig] int ShareExists(int dsid);
    void GetSharePermissions(int dsid, out int role);
    void SharePrinters();
    void StopSharingPrinters();
    [PreserveSig] int ArePrintersShared();
  }
  [ComImport, Guid("49F371E1-8C5C-4d9c-9A3B-54A6827F513C")]
  class SharingConfigurationManager {}
  public static string Probe() {
    var mgr = (ISharingConfigurationManager)new SharingConfigurationManager();
    int hr = mgr.ShareExists(2); // DEFSHAREID_PUBLIC
    if (hr == 0) {
      int role;
      mgr.GetSharePermissions(2, out role);
      return "on;role=" + role;
    }
    if (hr == 1) return "off;role=-1"; // S_FALSE
    return "err;hr=" + hr;
  }
  public static string SetPublic(bool on) {
    var mgr = (ISharingConfigurationManager)new SharingConfigurationManager();
    if (on) mgr.CreateShare(2, 2); // DEFSHAREID_PUBLIC + SHARE_ROLE_CO_OWNER (read/write)
    else mgr.DeleteShare(2);
    return Probe();
  }
}
"@
[RuddersetShareCfg]::Probe()
"#;
    let out = run_powershell(script)?.trim().to_ascii_lowercase();
    if out.starts_with("on") || out.starts_with("off") {
        Ok(out)
    } else {
        Err(DomainError::ProviderError(format!(
            "ISharingConfigurationManager 公共文件夹探测失败: {out}"
        )))
    }
}

fn set_public_folder_sharing(want_on: bool) -> Result<String, DomainError> {
    let flag = if want_on { "$true" } else { "$false" };
    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class RuddersetShareCfg {{
  [ComImport, Guid("B4CD448A-9C86-4466-9201-2E62105B87AE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
  interface ISharingConfigurationManager {{
    void CreateShare(int dsid, int role);
    void DeleteShare(int dsid);
    [PreserveSig] int ShareExists(int dsid);
    void GetSharePermissions(int dsid, out int role);
    void SharePrinters();
    void StopSharingPrinters();
    [PreserveSig] int ArePrintersShared();
  }}
  [ComImport, Guid("49F371E1-8C5C-4d9c-9A3B-54A6827F513C")]
  class SharingConfigurationManager {{}}
  public static string Probe() {{
    var mgr = (ISharingConfigurationManager)new SharingConfigurationManager();
    int hr = mgr.ShareExists(2);
    if (hr == 0) {{
      int role;
      mgr.GetSharePermissions(2, out role);
      return "on;role=" + role;
    }}
    if (hr == 1) return "off;role=-1";
    return "err;hr=" + hr;
  }}
  public static string SetPublic(bool on) {{
    var mgr = (ISharingConfigurationManager)new SharingConfigurationManager();
    if (on) mgr.CreateShare(2, 2);
    else mgr.DeleteShare(2);
    return Probe();
  }}
}}
"@
[RuddersetShareCfg]::SetPublic({flag})
"#
    );
    let out = run_powershell(&script)?.trim().to_ascii_lowercase();
    if out.starts_with("on") || out.starts_with("off") {
        Ok(out)
    } else {
        Err(DomainError::ProviderError(format!(
            "设置公共文件夹共享失败: {out}"
        )))
    }
}

fn on_off_token(v: Result<bool, DomainError>) -> String {
    match v {
        Ok(true) => "on".into(),
        Ok(false) => "off".into(),
        Err(e) => format!("err({e})"),
    }
}

/// Advanced sharing: discovery/fileshare (firewall groups) + public folder (ISharingConfigurationManager)
/// + password-protected sharing (LSA/LanmanServer) with readback. open remains labeled legacy fallback.
pub fn advanced_sharing_summary() -> String {
    let discovery = on_off_token(firewall_group_enabled(FW_GROUP_NETWORK_DISCOVERY));
    let fileshare = on_off_token(firewall_group_enabled(FW_GROUP_FILE_PRINTER_SHARING));
    let publicfolder = match public_folder_sharing_state() {
        Ok(s) => {
            if s.starts_with("on") {
                "on".into()
            } else if s.starts_with("off") {
                "off".into()
            } else {
                s
            }
        }
        Err(e) => format!("err({e})"),
    };
    let password = on_off_token(password_protected_sharing_on());
    format!(
        "advanced_sharing: discovery={discovery} fileshare={fileshare} publicfolder={publicfolder} password={password} ; note=firewall_groups+ISharingConfigurationManager+lsa; open=legacy_fallback_only"
    )
}

pub fn advanced_sharing_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "idle" || lower == "ready" || lower == "refresh" || lower == "list" {
        return Ok(advanced_sharing_summary());
    }
    if lower == "open" || lower == "launch" {
        let _ = crate::hidden_command("control.exe")
            .args([
                "/name",
                "Microsoft.NetworkAndSharingCenter",
                "/page",
                "Advanced",
            ])
            .spawn();
        return Ok(format!(
            "opened_legacy_advanced_sharing_ui_fallback ; {}",
            advanced_sharing_summary()
        ));
    }
    if let Some(rest) = lower.strip_prefix("publicfolder:") {
        let want = rest == "on" || rest == "1" || rest == "true" || rest == "enable";
        let after = set_public_folder_sharing(want)?;
        let on = after.starts_with("on");
        if on != want {
            return Err(DomainError::ProviderError(format!(
                "已设置公共文件夹共享，但回读为 {}（需要管理员权限？）",
                if on { "on" } else { "off" }
            )));
        }
        return Ok(format!(
            "ok; publicfolder={} verified=1 ; {}",
            if on { "on" } else { "off" },
            advanced_sharing_summary()
        ));
    }
    if let Some(rest) = lower
        .strip_prefix("password:")
        .or_else(|| lower.strip_prefix("passwordprotect:"))
        .or_else(|| lower.strip_prefix("pwd:"))
    {
        let want = rest == "on" || rest == "1" || rest == "true" || rest == "enable";
        set_password_protected_sharing(want)?;
        let after = password_protected_sharing_on()?;
        if after != want {
            return Err(DomainError::ProviderError(format!(
                "已设置密码保护共享，但回读为 {}（需要管理员权限？）",
                if after { "on" } else { "off" }
            )));
        }
        return Ok(format!(
            "ok; password={} verified=1 ; {}",
            if after { "on" } else { "off" },
            advanced_sharing_summary()
        ));
    }
    let (group, want, label) = if let Some(rest) = lower.strip_prefix("discovery:") {
        (
            FW_GROUP_NETWORK_DISCOVERY,
            rest == "on" || rest == "1" || rest == "true" || rest == "enable",
            "discovery",
        )
    } else if let Some(rest) = lower.strip_prefix("fileshare:") {
        (
            FW_GROUP_FILE_PRINTER_SHARING,
            rest == "on" || rest == "1" || rest == "true" || rest == "enable",
            "fileshare",
        )
    } else if let Some(rest) = lower.strip_prefix("sharing:") {
        (
            FW_GROUP_FILE_PRINTER_SHARING,
            rest == "on" || rest == "1" || rest == "true" || rest == "enable",
            "fileshare",
        )
    } else {
        return Err(DomainError::ValidationFailed(
            "未知高级共享命令（支持 discovery:on|off / fileshare:on|off / publicfolder:on|off / password:on|off / refresh / open）".into(),
        ));
    };
    set_firewall_group_enabled(group, want)?;
    let after = firewall_group_enabled(group)?;
    if after != want {
        return Err(DomainError::ProviderError(format!(
            "已设置 {label}，但回读为 {}（需要管理员权限？）",
            if after { "on" } else { "off" }
        )));
    }
    Ok(format!(
        "ok; {label}={} verified=1 ; {}",
        if after { "on" } else { "off" },
        advanced_sharing_summary()
    ))
}

/// Windows Search indexing: authoritative crawl scope via ISearchCrawlScopeManager
/// (CSearchManager -> GetCatalog -> GetCrawlScopeManager). Writes use AddUserScopeRule + SaveAll
/// with IncludedInCrawlScope readback. Listing prefers EnumerateScopeRules; if the COM enumerator
/// cannot be walked from PowerShell late-bind, falls back to the CSM WorkingSetRules persistence
/// mirror for display only (never used as the write path).
pub fn search_indexing_summary() -> String {
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$svc = Get-Service -Name WSearch -ErrorAction SilentlyContinue
$svcState = if ($svc) { $svc.Status.ToString().ToLowerInvariant() } else { 'missing' }
$inc = New-Object System.Collections.Generic.List[string]
$exc = New-Object System.Collections.Generic.List[string]
$listSrc = 'unavailable'
function Short-ScopeUrl([string]$url) {
  if ([string]::IsNullOrWhiteSpace($url)) { return $null }
  $short = ($url -replace '^file:///','') -replace '/$',''
  return $short
}
function Add-Rule([string]$url, [bool]$include) {
  $short = Short-ScopeUrl $url
  if (-not $short) { return }
  if ($include) { if (-not $inc.Contains($short)) { [void]$inc.Add($short) } }
  else { if (-not $exc.Contains($short)) { [void]$exc.Add($short) } }
}
function Try-EnumerateCsm($csm) {
  try {
    $enum = $csm.EnumerateScopeRules()
    if ($null -eq $enum) { return $false }
    $walked = $false
    try {
      foreach ($rule in $enum) {
        $walked = $true
        $url = $null; $isInc = $false
        try { $url = [string]$rule.PatternOrURL } catch { try { $url = [string]$rule.get_PatternOrURL() } catch {} }
        try { $isInc = [bool]$rule.IsIncluded } catch { try { $isInc = [bool]$rule.get_IsIncluded() } catch { $isInc = $false } }
        Add-Rule $url $isInc
      }
      if ($walked) { return $true }
    } catch {}
    for ($i = 0; $i -lt 512; $i++) {
      $rule = $null
      try {
        $arr = New-Object Object[] 1
        $fetched = [uint32]0
        $null = $enum.Next(1, $arr, [ref]$fetched)
        if ($fetched -lt 1 -or $null -eq $arr[0]) { break }
        $rule = $arr[0]
      } catch {
        try { $rule = $enum.Next(1) } catch { break }
        if ($null -eq $rule) { break }
      }
      $walked = $true
      $url = $null; $isInc = $false
      try { $url = [string]$rule.PatternOrURL } catch { try { $url = [string]$rule.get_PatternOrURL() } catch {} }
      try { $isInc = [bool]$rule.IsIncluded } catch { try { $isInc = [bool]$rule.get_IsIncluded() } catch { $isInc = $false } }
      Add-Rule $url $isInc
    }
    return $walked
  } catch { return $false }
}
function Read-WorkingSetRulesMirror {
  $rulesPath = 'HKLM:\SOFTWARE\Microsoft\Windows Search\CrawlScopeManager\Windows\SystemIndex\WorkingSetRules'
  if (-not (Test-Path $rulesPath)) { return }
  Get-ChildItem $rulesPath -ErrorAction SilentlyContinue | ForEach-Object {
    $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
    if (-not $p) { return }
    $url = [string]$p.URL
    if ([string]::IsNullOrWhiteSpace($url)) { return }
    $include = 0
    try { $include = [int]$p.Include } catch { $include = 0 }
    Add-Rule $url ($include -ne 0)
  }
}
try {
  $t = [type]::GetTypeFromCLSID([guid]'7D096C5F-AC08-4F1F-BEB7-5C22C517CE39')
  if ($null -eq $t) { throw 'CSearchManager CLSID unavailable' }
  $mgr = [Activator]::CreateInstance($t)
  $cat = $mgr.GetCatalog('SystemIndex')
  $csm = $cat.GetCrawlScopeManager()
  if (Try-EnumerateCsm $csm) {
    $listSrc = 'ISearchCrawlScopeManager.EnumerateScopeRules'
  } else {
    Read-WorkingSetRulesMirror
    $listSrc = 'WorkingSetRules_CSM_persistence_mirror'
  }
} catch {
  Read-WorkingSetRulesMirror
  if ($listSrc -eq 'unavailable') { $listSrc = 'WorkingSetRules_CSM_persistence_mirror' }
  if ($inc.Count -eq 0 -and $exc.Count -eq 0) { $listSrc = "error:$($_.Exception.Message)" }
}
$incS = if ($inc.Count -eq 0) { '(none)' } else { ($inc | Select-Object -First 24) -join '||' }
$excS = if ($exc.Count -eq 0) { '(none)' } else { ($exc | Select-Object -First 24) -join '||' }
"search_index: service=$svcState included=$incS excluded=$excS ; note=write=ISearchCrawlScopeManager.AddUserScopeRule+SaveAll; list=$listSrc; open=srchadmin_fallback"
"#;
    match run_powershell(script) {
        Ok(s) => {
            let t = s.trim();
            if t.is_empty() {
                "search_index: service=unknown included=(none) excluded=(none) ; note=empty_powershell".into()
            } else {
                t.to_string()
            }
        }
        Err(e) => format!(
            "search_index: service=err included=(none) excluded=(none) ; note={e}"
        ),
    }
}

fn search_set_scope_include(url: &str, include: bool) -> Result<(), DomainError> {
    let url_ps = url.replace('\'', "''");
    let inc = if include { "$true" } else { "$false" };
    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
$url = '{url_ps}'
$include = {inc}
$t = [type]::GetTypeFromCLSID([guid]'7D096C5F-AC08-4F1F-BEB7-5C22C517CE39')
if ($null -eq $t) {{ throw 'CSearchManager CLSID unavailable' }}
$mgr = [Activator]::CreateInstance($t)
$cat = $mgr.GetCatalog('SystemIndex')
$csm = $cat.GetCrawlScopeManager()
$csm.AddUserScopeRule($url, $include, $true, 0)
$csm.SaveAll()
$check = $false
try {{ $check = [bool]$csm.IncludedInCrawlScope($url) }} catch {{
  throw "IncludedInCrawlScope readback failed: $($_.Exception.Message)"
}}
if ($include) {{
  if (-not $check) {{ throw "readback failed: expected IncludedInCrawlScope=true for $url" }}
}} else {{
  if ($check) {{ throw "readback failed: expected IncludedInCrawlScope=false for $url (exclusion)" }}
}}
'ok'
"#
    );
    let out = run_powershell(&script)?;
    if !out.to_ascii_lowercase().contains("ok") {
        return Err(DomainError::ProviderError(format!(
            "ISearchCrawlScopeManager 写入未确认: {out}"
        )));
    }
    Ok(())
}

pub fn search_indexing_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "idle" || lower == "ready" || lower == "refresh" || lower == "list" {
        return Ok(search_indexing_summary());
    }
    if lower == "open" || lower == "launch" {
        let _ = crate::hidden_command("control.exe")
            .arg("srchadmin.dll")
            .spawn();
        return Ok(format!(
            "opened_srchadmin_fallback ; {}",
            search_indexing_summary()
        ));
    }
    if lower == "rebuild" || lower == "reindex" {
        let script = r#"
$ErrorActionPreference = 'Stop'
$t = [type]::GetTypeFromCLSID([guid]'7D096C5F-AC08-4F1F-BEB7-5C22C517CE39')
$mgr = [Activator]::CreateInstance($t)
$cat = $mgr.GetCatalog('SystemIndex')
$cat.Reindex()
'reindex_requested'
"#;
        match run_powershell(script) {
            Ok(s) if s.to_ascii_lowercase().contains("reindex") => Ok(format!(
                "ok; rebuild=requested ; {}",
                search_indexing_summary()
            )),
            Ok(s) => Err(DomainError::ProviderError(format!(
                "重建索引未确认: {s}"
            ))),
            Err(e) => Err(e),
        }
    } else if let Some(path) = raw.strip_prefix("exclude:") {
        let url = crate::search_format::search_scope_url_from_path(path)?;
        search_set_scope_include(&url, false)?;
        Ok(format!(
            "ok; excluded={} ; {}",
            path.trim(),
            search_indexing_summary()
        ))
    } else if let Some(path) = raw.strip_prefix("include:") {
        let url = crate::search_format::search_scope_url_from_path(path)?;
        search_set_scope_include(&url, true)?;
        Ok(format!(
            "ok; included={} ; {}",
            path.trim(),
            search_indexing_summary()
        ))
    } else {
        Err(DomainError::ValidationFailed(
            "未知搜索索引命令（支持 refresh|exclude:<path>|include:<path>|rebuild|open）".into(),
        ))
    }
}

/// Adapter protocol bindings via Get/Enable/Disable-NetAdapterBinding (IPv4/IPv6 + common bindings).
pub fn adapter_bindings_summary() -> String {
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$want = @('ms_tcpip','ms_tcpip6','ms_server','ms_msclient','ms_lltdio','ms_rspndr','ms_pacer')
$rows = @()
Get-NetAdapter -Physical | Where-Object { $_.Status -ne $null } | Select-Object -First 12 | ForEach-Object {
  $n = $_.Name
  $binds = Get-NetAdapterBinding -Name $n -ErrorAction SilentlyContinue | Where-Object { $want -contains $_.ComponentID }
  foreach ($b in $binds) {
    $en = if ($b.Enabled) { 'on' } else { 'off' }
    $rows += ("{0}|{1}|{2}" -f $n, $b.ComponentID, $en)
  }
}
$global6 = (Get-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' -Name DisabledComponents -ErrorAction SilentlyContinue).DisabledComponents
if ($null -eq $global6) { $global6 = 0 }
$g6 = if ([int]$global6 -eq 0) { 'ipv6_enabled' } else { 'ipv6_disabled' }
$list = if ($rows.Count -eq 0) { '(none)' } else { $rows -join '||' }
"adapter_bindings: global6=$g6 items=$list ; note=NetAdapterBinding+DisabledComponents"
"#;
    match run_powershell(script) {
        Ok(s) => {
            let t = s.trim();
            if t.is_empty() {
                "adapter_bindings: global6=unknown items=(none) ; note=empty".into()
            } else {
                t.to_string()
            }
        }
        Err(e) => format!("adapter_bindings: global6=err items=(none) ; note={e}"),
    }
}

pub fn adapter_bindings_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty() || lower == "idle" || lower == "ready" || lower == "refresh" || lower == "list" {
        return Ok(adapter_bindings_summary());
    }
    if lower == "ipv6_enabled" || lower == "global6:on" || lower == "global6:enable" {
        let script = r#"
New-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' -Name DisabledComponents -PropertyType DWord -Value 0 -Force | Out-Null
Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' -Name DisabledComponents -Value 0
'ok'
"#;
        let _ = run_powershell(script)?;
        return Ok(format!(
            "ok; global6=ipv6_enabled verified_pending_reboot ; {}",
            adapter_bindings_summary()
        ));
    }
    if lower == "ipv6_disabled" || lower == "global6:off" || lower == "global6:disable" {
        let script = r#"
New-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' -Name DisabledComponents -PropertyType DWord -Value 255 -Force | Out-Null
Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters' -Name DisabledComponents -Value 255
'ok'
"#;
        let _ = run_powershell(script)?;
        return Ok(format!(
            "ok; global6=ipv6_disabled verified_pending_reboot ; {}",
            adapter_bindings_summary()
        ));
    }
    if let Some(rest) = raw.strip_prefix("bind:") {
        let parts: Vec<&str> = rest.splitn(3, ':').collect();
        if parts.len() != 3 {
            return Err(DomainError::ValidationFailed(
                "bind 格式: bind:<适配器名>:<组件ID>:<on|off>，例如 bind:Ethernet:ms_tcpip6:off".into(),
            ));
        }
        let adapter = parts[0].trim();
        let component = parts[1].trim();
        let state = parts[2].trim().to_ascii_lowercase();
        if adapter.is_empty() || component.is_empty() {
            return Err(DomainError::ValidationFailed(
                "适配器名与组件 ID 不能为空".into(),
            ));
        }
        if !adapter
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.' | '(' | ')'))
        {
            return Err(DomainError::ValidationFailed(
                "适配器名含非法字符".into(),
            ));
        }
        if !component
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(DomainError::ValidationFailed(
                "组件 ID 仅允许字母数字与下划线".into(),
            ));
        }
        let want_on = state == "on" || state == "1" || state == "true" || state == "enable";
        if !(want_on || state == "off" || state == "0" || state == "false" || state == "disable") {
            return Err(DomainError::ValidationFailed(
                "绑定状态须为 on 或 off".into(),
            ));
        }
        let cmdlet = if want_on {
            "Enable-NetAdapterBinding"
        } else {
            "Disable-NetAdapterBinding"
        };
        let script = format!(
            "$ErrorActionPreference='Stop'; {cmdlet} -Name '{a}' -ComponentID '{c}' -ErrorAction Stop; $b=Get-NetAdapterBinding -Name '{a}' -ComponentID '{c}' -ErrorAction Stop; if ($b.Enabled) {{ 'on' }} else {{ 'off' }}",
            a = adapter.replace('\'', "''"),
            c = component.replace('\'', "''"),
        );
        let after = run_powershell(&script)?.trim().to_ascii_lowercase();
        let on = after == "on" || after == "true";
        if on != want_on {
            return Err(DomainError::ProviderError(format!(
                "已设置绑定 {adapter}/{component}，但回读为 {after}（需要管理员权限？）"
            )));
        }
        return Ok(format!(
            "ok; bind={adapter}|{component}|{} verified=1 ; {}",
            if on { "on" } else { "off" },
            adapter_bindings_summary()
        ));
    }
    Err(DomainError::ValidationFailed(
        "未知网卡绑定命令（支持 refresh|ipv6_enabled|ipv6_disabled|bind:<名>:<组件>:<on|off>）".into(),
    ))
}

/// Disk Cleanup: in-app VolumeCaches category scan/list (no deletes).
/// open/launch still opens interactive cleanmgr as an explicitly labeled fallback.
/// Destructive purge is not implemented in-app — never silently deletes user files.
pub fn disk_cleanup_summary() -> String {
    let script = r#"
$ErrorActionPreference = 'SilentlyContinue'
$path = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VolumeCaches'
$rows = New-Object System.Collections.Generic.List[string]
if (Test-Path $path) {
  Get-ChildItem $path -ErrorAction SilentlyContinue | Sort-Object PSChildName | ForEach-Object {
    $key = $_.PSChildName
    $p = Get-ItemProperty $_.PSPath -ErrorAction SilentlyContinue
    $display = $null
    if ($p) {
      try { $display = [string]$p.Display } catch {}
      if ([string]::IsNullOrWhiteSpace($display)) {
        try { $display = [string]$p.PriorityDisplay } catch {}
      }
      if ([string]::IsNullOrWhiteSpace($display)) {
        try { $display = [string]$p.'(default)' } catch {}
      }
    }
    if ([string]::IsNullOrWhiteSpace($display)) { $display = $key }
    $display = ($display -replace '[\r\n\|]+',' ').Trim()
    [void]$rows.Add(("{0}|{1}" -f $key, $display))
  }
}
$n = $rows.Count
$items = if ($n -eq 0) { '(none)' } else { ($rows | Select-Object -First 64) -join '||' }
$trunc = if ($n -gt 64) { 1 } else { 0 }
"disk_cleanup: categories=$n truncated=$trunc items=$items ; note=VolumeCaches_scan_only; open=cleanmgr_interactive_fallback; purge_not_implemented"
"#;
    match run_powershell(script) {
        Ok(s) => {
            let t = s.trim();
            if t.is_empty() {
                crate::format_disk_cleanup_summary(&[])
            } else {
                t.to_string()
            }
        }
        Err(e) => format!(
            "disk_cleanup: categories=0 truncated=0 items=(none) ; note=error:{e}; open=cleanmgr_interactive_fallback; purge_not_implemented"
        ),
    }
}

pub fn open_disk_cleanup(cmd: &str) -> Result<String, DomainError> {
    disk_cleanup_apply(cmd)
}

pub fn disk_cleanup_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    let lower = c.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "scan" {
        return Ok(disk_cleanup_summary());
    }
    if lower == "idle" || lower == "ready" {
        return Err(DomainError::ValidationFailed(
            "磁盘清理状态占位 ready/idle 不是可执行命令；请用 scan 扫描类别或 open 打开 cleanmgr 后备".into(),
        ));
    }
    if lower == "open" || lower == "launch" {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let exe = std::path::PathBuf::from(&root)
            .join("System32")
            .join("cleanmgr.exe");
        if !exe.is_file() {
            return Err(DomainError::ProviderError(format!(
                "找不到磁盘清理程序 {}，未执行任何删除",
                exe.display()
            )));
        }
        crate::hidden_command(&exe)
            .spawn()
            .map_err(|e| DomainError::ProviderError(format!("启动磁盘清理失败: {e}")))?;
        return Ok(format!(
            "opened_cleanmgr_fallback; {}",
            disk_cleanup_summary()
        ));
    }
    if lower.starts_with("purge") || lower.starts_with("delete") || lower.starts_with("clean:") {
        return Err(DomainError::OperationNotPermitted(
            "advanced.cleanmgr".into(),
            "Rudderset 不在应用内静默删除磁盘清理类别文件；请用 scan 查看类别，或 open 启动系统 cleanmgr 由你确认。".into(),
        ));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知磁盘清理命令 '{c}'（支持: scan|refresh|list|open）。不会静默删除文件"
    )))
}

pub fn family_options_summary() -> String {
    #[cfg(windows)]
    {
        let output = crate::hidden_command("net")
            .args(["user"])
            .output();
        let users = match output {
            Ok(o) if o.status.success() => {
                let s = String::from_utf8_lossy(&o.stdout);
                let mut names = Vec::new();
                for line in s.lines() {
                    let line = line.trim();
                    if line.is_empty()
                        || line.contains("---")
                        || line.starts_with("User accounts")
                        || line.starts_with("The command")
                        || line.contains("accounts for")
                        || line.starts_with("命令成功")
                        || line.contains("用户帐户")
                    {
                        continue;
                    }
                    for part in line.split_whitespace() {
                        if part.len() > 1 {
                            names.push(part.to_string());
                        }
                    }
                }
                names
            }
            _ => Vec::new(),
        };
        if users.is_empty() {
            "family: users=(none) ; note=cloud_family_wizard_via_system".into()
        } else {
            format!(
                "family: users={} ; note=cloud_family_wizard_via_system",
                users.join("||")
            )
        }
    }
    #[cfg(not(windows))]
    {
        "family: users=SandboxUser||ChildDemo ; note=cloud_family_wizard_via_system".into()
    }
}

pub fn email_accounts_summary() -> String {
    #[cfg(windows)]
    {
        let mut clues = Vec::new();
        // IdentityCRL often holds Microsoft account identity hints.
        let hku = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        if let Ok(key) = hku.open_subkey(r"Software\Microsoft\IdentityCRL\UserExtendedProperties") {
            for name in key.enum_keys().filter_map(|k| k.ok()).take(8) {
                clues.push(format!("msa:{name}"));
            }
        }
        if let Ok(key) = hku.open_subkey(r"Software\Microsoft\Office\16.0\Common\Identity\Identities") {
            for name in key.enum_keys().filter_map(|k| k.ok()).take(8) {
                clues.push(format!("office:{name}"));
            }
        }
        let who = crate::hidden_command("whoami")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        if !who.is_empty() {
            clues.insert(0, format!("session:{who}"));
        }
        if clues.is_empty() {
            "email_accounts: (none) ; note=add_remove_via_system".into()
        } else {
            format!(
                "email_accounts: {} ; note=add_remove_via_system",
                clues.join("||")
            )
        }
    }
    #[cfg(not(windows))]
    {
        "email_accounts: session=sandbox\\user||msa:demo@example.com ; note=add_remove_via_system".into()
    }
}

pub fn cabc_brightness_summary() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        // Ambient adaptive brightness (lighting), not content CABC.
        let ambient = hklm
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\AdaptiveBrightness")
            .ok()
            .and_then(|k| k.get_value::<u32, _>("Enabled").ok());
        // Content adaptive brightness often surfaces as FeatureTestControl bits on display adapters.
        let mut feature_hits = 0u32;
        if let Ok(class_key) =
            hklm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}")
        {
            for name in class_key.enum_keys().filter_map(|k| k.ok()) {
                if name.len() != 4 || !name.chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                if let Ok(sub) = class_key.open_subkey(&name) {
                    if sub.get_value::<u32, _>("FeatureTestControl").ok().is_some() {
                        feature_hits += 1;
                    }
                }
            }
        }
        format!(
            "cabc: ambient={} feature_test_adapters={} ; note=content_cabc_oem_specific_use_system_display",
            match ambient {
                Some(0) => "off",
                Some(_) => "on",
                None => "unknown",
            },
            feature_hits
        )
    }
    #[cfg(not(windows))]
    {
        "cabc: ambient=unknown feature_test_adapters=0 ; note=content_cabc_oem_specific_use_system_display".into()
    }
}

pub fn update_history_summary() -> String {
    #[cfg(windows)]
    {
        let script = r#"
$ErrorActionPreference = 'Stop'
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$total = 0
try { $total = [int]$searcher.GetTotalHistoryCount() } catch { $total = 0 }
$n = [Math]::Min(15, [Math]::Max(0, $total))
$rows = New-Object System.Collections.Generic.List[string]
if ($n -gt 0) {
  $hist = $searcher.QueryHistory(0, $n)
  for ($i = 0; $i -lt $hist.Count; $i++) {
    $h = $hist.Item($i)
    $title = (([string]$h.Title) -replace '[\x00-\x1f\|]+',' ').Trim()
    if ([string]::IsNullOrWhiteSpace($title)) { continue }
    $date = try { ([datetime]$h.Date).ToString('yyyy-MM-dd') } catch { 'unknown' }
    $result = try { [string]$h.ResultCode } catch { '?' }
    $rows.Add(($date + '|' + $result + '|' + $title))
  }
}
$list = if ($rows.Count -eq 0) { '(none)' } else { ($rows -join '||') }
[Console]::Out.Write(('update_history: total=' + $total + '; recent=' + $list + '; note=wua_queryhistory_readonly'))
"#;
        match run_powershell(script) {
            Ok(out) if !out.trim().is_empty() => out.trim().to_string(),
            Ok(_) => "update_history: total=0; recent=(none); note=wua_queryhistory_readonly".into(),
            Err(e) => format!(
                "update_history: total=0; recent=(none); note=unavailable err={}",
                e
            ),
        }
    }
    #[cfg(not(windows))]
    {
        "update_history: total=1; recent=2026-01-01|2|Sandbox Cumulative Update; note=wua_queryhistory_readonly".into()
    }
}

fn optional_updates_cache() -> &'static std::sync::Mutex<Vec<(String, String, bool)>> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<Vec<(String, String, bool)>>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

fn optional_last_scan_clue() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        hklm.open_subkey(r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings")
            .ok()
            .and_then(|k| k.get_value::<String, _>("LastToastProgressScanTime").ok())
            .or_else(|| {
                hklm.open_subkey(r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings")
                    .ok()
                    .and_then(|k| k.get_value::<String, _>("LastSuccessfulScanTimestamp").ok())
            })
            .unwrap_or_else(|| "unknown".into())
    }
    #[cfg(not(windows))]
    {
        "sandbox".into()
    }
}

fn format_optional_updates_summary(items: &[(String, String, bool)]) -> String {
    let last = optional_last_scan_clue();
    let list = if items.is_empty() {
        "(none)".to_string()
    } else {
        items
            .iter()
            .map(|(id, title, opt)| {
                let flag = if *opt { "optional" } else { "other" };
                format!("{flag}|{title}|{id}")
            })
            .collect::<Vec<_>>()
            .join("||")
    };
    format!(
        "optional_updates: count={} last_scan_clue={} items={} ; note=wua_com_list_install",
        items.len(),
        last,
        list
    )
}

pub fn optional_updates_summary() -> String {
    let items = optional_updates_cache()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    format_optional_updates_summary(&items)
}
/// Search optional / browse-only / driver updates via Windows Update Agent COM.
fn optional_updates_wua_search() -> Result<Vec<(String, String, bool)>, DomainError> {
    #[cfg(windows)]
    {
        let script = r#"
$ErrorActionPreference = 'Stop'
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$searcher.Online = $true
$result = $searcher.Search('IsInstalled=0 and IsHidden=0')
$rows = New-Object System.Collections.Generic.List[string]
for ($i = 0; $i -lt $result.Updates.Count; $i++) {
  $u = $result.Updates.Item($i)
  $isDriver = $false
  try {
    for ($c = 0; $c -lt $u.Categories.Count; $c++) {
      $name = [string]$u.Categories.Item($c).Name
      if ($name -match 'Driver') { $isDriver = $true; break }
    }
  } catch {}
  $keep = $false
  try { if ($u.IsOptional) { $keep = $true } } catch {}
  try { if ($u.BrowseOnly) { $keep = $true } } catch {}
  if ($isDriver) { $keep = $true }
  if (-not $keep) { continue }
  $id = [string]$u.Identity.UpdateID
  $title = (([string]$u.Title) -replace '[\x00-\x1f\|]+',' ').Trim()
  $opt = $false
  try { $opt = [bool]$u.IsOptional } catch { $opt = $isDriver }
  $flag = if ($opt) { '1' } else { '0' }
  $rows.Add(($id + [char]9 + $title + [char]9 + $flag))
}
[Console]::Out.Write(($rows -join [char]10))
"#;
        let out = run_powershell(script)?;
        let mut items: Vec<(String, String, bool)> = Vec::new();
        for line in out.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.splitn(3, '\t').collect();
            if parts.len() < 2 {
                continue;
            }
            let id = parts[0].trim().to_string();
            let title = parts[1].trim().to_string();
            if id.is_empty() || title.is_empty() {
                continue;
            }
            let opt = parts.get(2).map(|s| s.trim() == "1").unwrap_or(true);
            items.push((id, title, opt));
        }
        if let Ok(mut g) = optional_updates_cache().lock() {
            *g = items.clone();
        }
        Ok(items)
    }
    #[cfg(not(windows))]
    {
        let items = vec![(
            "sandbox-optional-1".into(),
            "Sandbox Optional Update Demo".into(),
            true,
        )];
        if let Ok(mut g) = optional_updates_cache().lock() {
            *g = items.clone();
        }
        Ok(items)
    }
}

fn optional_updates_wua_install(update_id: &str) -> Result<String, DomainError> {
    let update_id = update_id.trim();
    if update_id.is_empty() {
        return Err(DomainError::ValidationFailed(
            "install: 后需要 UpdateID".into(),
        ));
    }
    if let Ok(g) = optional_updates_cache().lock() {
        if !g.is_empty() && !g.iter().any(|(id, _, _)| id == update_id) {
            return Err(DomainError::ValidationFailed(format!(
                "UpdateID '{update_id}' 不在最近一次可选更新扫描结果中；请先 scan"
            )));
        }
    }
    #[cfg(windows)]
    {
        let safe_id = update_id.replace(char::from_u32(0x27).unwrap(), "").replace(char::from_u32(0x22).unwrap(), "");
        let script = format!(
            r#"$ErrorActionPreference = 'Stop'
$want = '{id}'
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$searcher.Online = $true
$result = $searcher.Search('IsInstalled=0 and IsHidden=0')
$coll = New-Object -ComObject Microsoft.Update.UpdateColl
$found = $false
for ($i = 0; $i -lt $result.Updates.Count; $i++) {{
  $u = $result.Updates.Item($i)
  if ([string]$u.Identity.UpdateID -eq $want) {{
    if (-not $u.EulaAccepted) {{ $u.AcceptEula() | Out-Null }}
    [void]$coll.Add($u)
    $found = $true
    break
  }}
}}
if (-not $found) {{ throw "update_not_found:$want" }}
$downloader = $session.CreateUpdateDownloader()
$downloader.Updates = $coll
$dl = $downloader.Download()
if ($dl.ResultCode -gt 3) {{ throw "download_failed:$($dl.ResultCode)" }}
$installer = $session.CreateUpdateInstaller()
$installer.Updates = $coll
$inst = $installer.Install()
Write-Output ("installed id=$want result=$($inst.ResultCode) reboot=$($inst.RebootRequired)")
"#,
            id = safe_id
        );
        let out = run_powershell(&script)?;
        Ok(out)
    }
    #[cfg(not(windows))]
    {
        Ok(format!(
            "installed id={update_id} result=2 reboot=False (sandbox)"
        ))
    }
}

pub fn optional_updates_scan(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let c = raw.to_ascii_lowercase();
    if c.is_empty() || c == "refresh" || c == "idle" || c == "ready" {
        return Ok(optional_updates_summary());
    }
    if c == "scan" || c == "startscan" || c == "list" {
        #[cfg(windows)]
        {
            let _ = crate::hidden_command("UsoClient.exe")
                .arg("StartInteractiveScan")
                .status();
        }
        let items = optional_updates_wua_search()?;
        return Ok(format_optional_updates_summary(&items));
    }
    if let Some(id) = raw.strip_prefix("install:") {
        let msg = optional_updates_wua_install(id)?;
        let _ = optional_updates_wua_search();
        return Ok(format!("{msg} ; {}", optional_updates_summary()));
    }
    if c == "open" {
        #[cfg(windows)]
        {
            let _ = crate::hidden_command("cmd")
                .args([
                    "/C",
                    "start",
                    "",
                    "ms-settings:windowsupdate-optionalupdates",
                ])
                .status();
        }
        return Ok(format!(
            "opened_system_optional_updates_page ; {}",
            optional_updates_summary()
        ));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知可选更新命令 '{cmd}'（支持 scan / list / install:<UpdateID> / refresh / open）"
    )))
}


#[derive(Clone, Debug)]
struct WindowsUpdateItem {
    id: String,
    title: String,
    size_kb: u64,
}

#[derive(Clone, Debug)]
struct WindowsUpdateCache {
    state: String,
    last_check: String,
    items: Vec<WindowsUpdateItem>,
    note: String,
}

impl Default for WindowsUpdateCache {
    fn default() -> Self {
        Self {
            state: "idle".into(),
            last_check: "never".into(),
            items: Vec::new(),
            note: "not_checked_yet".into(),
        }
    }
}

fn windows_update_cache() -> &'static std::sync::Mutex<WindowsUpdateCache> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<WindowsUpdateCache>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(WindowsUpdateCache::default()))
}

fn format_windows_update_summary(cache: &WindowsUpdateCache) -> String {
    let list = if cache.items.is_empty() {
        "(none)".to_string()
    } else {
        cache
            .items
            .iter()
            .map(|it| {
                let title = it.title.replace('|', "/").replace(';', ",");
                format!("{}|{}|{}", title, it.id, it.size_kb)
            })
            .collect::<Vec<_>>()
            .join("||")
    };
    format!(
        "windows_update: state={}; count={}; last_check={}; items={}; note={}",
        cache.state,
        cache.items.len(),
        cache.last_check,
        list,
        cache.note
    )
}

fn windows_update_load_persisted(cache: &mut WindowsUpdateCache) {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey(r"Software\Rudderset") {
            if let Ok(last) = key.get_value::<String, _>("WindowsUpdateLastCheck") {
                if cache.last_check == "never" && !last.is_empty() {
                    cache.last_check = last;
                    if cache.state == "idle" {
                        if let Ok(state) = key.get_value::<String, _>("WindowsUpdateLastState") {
                            if !state.is_empty() { cache.state = state; }
                        }
                        if let Ok(count) = key.get_value::<u32, _>("WindowsUpdateLastCount") {
                            // count alone without items still helps status label
                            let _ = count;
                        }
                    }
                }
            }
        }
    }
}

fn windows_update_persist(cache: &WindowsUpdateCache) {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((key, _)) = hkcu.create_subkey(r"Software\Rudderset") {
            let _ = key.set_value("WindowsUpdateLastCheck", &cache.last_check);
            let _ = key.set_value("WindowsUpdateLastState", &cache.state);
            let _ = key.set_value("WindowsUpdateLastCount", &(cache.items.len() as u32));
        }
    }
}

pub fn windows_update_summary() -> String {
    let mut cache = windows_update_cache()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    windows_update_load_persisted(&mut cache);
    format_windows_update_summary(&cache)
}

fn windows_update_now_stamp() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Search ALL pending (not installed, not hidden) updates via WUA COM.
fn windows_update_wua_search() -> Result<Vec<WindowsUpdateItem>, DomainError> {
    #[cfg(windows)]
    {
        let script = r#"
$ErrorActionPreference = 'Stop'
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$searcher.Online = $true
$result = $searcher.Search('IsInstalled=0 and IsHidden=0')
$rows = New-Object System.Collections.Generic.List[string]
for ($i = 0; $i -lt $result.Updates.Count; $i++) {
  $u = $result.Updates.Item($i)
  $id = [string]$u.Identity.UpdateID
  $title = (([string]$u.Title) -replace '[\x00-\x1f\|;]+',' ').Trim()
  if ([string]::IsNullOrWhiteSpace($id) -or [string]::IsNullOrWhiteSpace($title)) { continue }
  $sizeKb = 0
  try {
    $bytes = [int64]$u.MaxDownloadSize
    if ($bytes -gt 0) { $sizeKb = [int64][Math]::Ceiling($bytes / 1024.0) }
  } catch {}
  $rows.Add(($id + [char]9 + $title + [char]9 + [string]$sizeKb))
}
[Console]::Out.Write(($rows -join [char]10))
"#;
        let out = run_powershell(script)?;
        let mut items: Vec<WindowsUpdateItem> = Vec::new();
        for line in out.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.splitn(3, '\t').collect();
            if parts.len() < 2 {
                continue;
            }
            let id = parts[0].trim().to_string();
            let title = parts[1].trim().to_string();
            if id.is_empty() || title.is_empty() {
                continue;
            }
            let size_kb = parts
                .get(2)
                .and_then(|s| s.trim().parse::<u64>().ok())
                .unwrap_or(0);
            items.push(WindowsUpdateItem { id, title, size_kb });
        }
        Ok(items)
    }
    #[cfg(not(windows))]
    {
        Ok(vec![
            WindowsUpdateItem {
                id: "sandbox-wu-1".into(),
                title: "Sandbox Cumulative Update (Demo)".into(),
                size_kb: 2048,
            },
            WindowsUpdateItem {
                id: "sandbox-wu-2".into(),
                title: "Sandbox Security Update (Demo)".into(),
                size_kb: 512,
            },
        ])
    }
}

fn windows_update_wua_install(update_id: &str) -> Result<String, DomainError> {
    let update_id = update_id.trim();
    if update_id.is_empty() {
        return Err(DomainError::ValidationFailed(
            "install: 后需要 UpdateID".into(),
        ));
    }
    if let Ok(g) = windows_update_cache().lock() {
        if !g.items.is_empty() && !g.items.iter().any(|it| it.id == update_id) {
            return Err(DomainError::ValidationFailed(format!(
                "UpdateID '{update_id}' 不在最近一次检查结果中；请先 check"
            )));
        }
    }
    #[cfg(windows)]
    {
        let safe_id = update_id
            .replace(char::from_u32(0x27).unwrap(), "")
            .replace(char::from_u32(0x22).unwrap(), "");
        let script = format!(
            r#"$ErrorActionPreference = 'Stop'
$want = '{id}'
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$searcher.Online = $true
$result = $searcher.Search('IsInstalled=0 and IsHidden=0')
$coll = New-Object -ComObject Microsoft.Update.UpdateColl
$found = $false
for ($i = 0; $i -lt $result.Updates.Count; $i++) {{
  $u = $result.Updates.Item($i)
  if ([string]$u.Identity.UpdateID -eq $want) {{
    if (-not $u.EulaAccepted) {{ $u.AcceptEula() | Out-Null }}
    [void]$coll.Add($u)
    $found = $true
    break
  }}
}}
if (-not $found) {{ throw "update_not_found:$want" }}
$downloader = $session.CreateUpdateDownloader()
$downloader.Updates = $coll
$dl = $downloader.Download()
if ($dl.ResultCode -gt 3) {{ throw "download_failed:$($dl.ResultCode)" }}
$installer = $session.CreateUpdateInstaller()
$installer.Updates = $coll
$inst = $installer.Install()
Write-Output ("installed id=$want result=$($inst.ResultCode) reboot=$($inst.RebootRequired)")
"#,
            id = safe_id
        );
        let out = run_powershell(&script)?;
        Ok(out)
    }
    #[cfg(not(windows))]
    {
        Ok(format!(
            "installed id={update_id} result=2 reboot=False (sandbox)"
        ))
    }
}

fn windows_update_wua_install_all(ids: &[String]) -> Result<String, DomainError> {
    if ids.is_empty() {
        return Err(DomainError::ValidationFailed(
            "没有可安装的更新；请先 check".into(),
        ));
    }
    #[cfg(windows)]
    {
        let safe_ids: Vec<String> = ids
            .iter()
            .map(|id| {
                id.replace(char::from_u32(0x27).unwrap(), "")
                    .replace(char::from_u32(0x22).unwrap(), "")
            })
            .filter(|id| !id.is_empty())
            .collect();
        if safe_ids.is_empty() {
            return Err(DomainError::ValidationFailed(
                "没有可安装的更新；请先 check".into(),
            ));
        }
        let id_list = safe_ids
            .iter()
            .map(|id| format!("'{id}'"))
            .collect::<Vec<_>>()
            .join(",");
        let script = format!(
            r#"$ErrorActionPreference = 'Stop'
$want = @({ids})
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$searcher.Online = $true
$result = $searcher.Search('IsInstalled=0 and IsHidden=0')
$coll = New-Object -ComObject Microsoft.Update.UpdateColl
for ($i = 0; $i -lt $result.Updates.Count; $i++) {{
  $u = $result.Updates.Item($i)
  $id = [string]$u.Identity.UpdateID
  if ($want -contains $id) {{
    if (-not $u.EulaAccepted) {{ $u.AcceptEula() | Out-Null }}
    [void]$coll.Add($u)
  }}
}}
if ($coll.Count -eq 0) {{ throw "updates_not_found" }}
$downloader = $session.CreateUpdateDownloader()
$downloader.Updates = $coll
$dl = $downloader.Download()
if ($dl.ResultCode -gt 3) {{ throw "download_failed:$($dl.ResultCode)" }}
$installer = $session.CreateUpdateInstaller()
$installer.Updates = $coll
$inst = $installer.Install()
Write-Output ("installed_all count=$($coll.Count) result=$($inst.ResultCode) reboot=$($inst.RebootRequired)")
"#,
            ids = id_list
        );
        let out = run_powershell(&script)?;
        Ok(out)
    }
    #[cfg(not(windows))]
    {
        Ok(format!(
            "installed_all count={} result=2 reboot=False (sandbox)",
            ids.len()
        ))
    }
}

/// In-app Windows Update: check / list / install via WUA (not UsoClient as primary UX).
pub fn windows_update_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let c = raw.to_ascii_lowercase();
    if c.is_empty() || c == "refresh" || c == "idle" || c == "ready" {
        return Ok(windows_update_summary());
    }
    if c == "check" || c == "scan" || c == "startscan" || c == "list" {
        match windows_update_wua_search() {
            Ok(items) => {
                let state = if items.is_empty() {
                    "up_to_date"
                } else {
                    "updates_available"
                };
                let mut guard = windows_update_cache()
                    .lock()
                    .map_err(|_| DomainError::ProviderError("windows_update cache lock".into()))?;
                guard.state = state.into();
                guard.last_check = windows_update_now_stamp();
                guard.items = items;
                guard.note = "wua_com_all_pending".into();
                windows_update_persist(&guard);
                Ok(format_windows_update_summary(&guard))
            }
            Err(e) => {
                let mut guard = windows_update_cache()
                    .lock()
                    .map_err(|_| DomainError::ProviderError("windows_update cache lock".into()))?;
                guard.state = "error".into();
                guard.last_check = windows_update_now_stamp();
                guard.note = format!(
                    "err={}",
                    e.to_string().replace(';', ",").replace('|', "/")
                );
                windows_update_persist(&guard);
                // Keep previous items so the UI still shows last known list.
                Ok(format_windows_update_summary(&guard))
            }
        }
    } else if let Some(id) = raw.strip_prefix("install:") {
        let msg = windows_update_wua_install(id)?;
        // Refresh list after install.
        let _ = windows_update_apply("check");
        Ok(format!("{msg} ; {}", windows_update_summary()))
    } else if c == "install_all" {
        let ids = windows_update_cache()
            .lock()
            .map(|g| g.items.iter().map(|it| it.id.clone()).collect::<Vec<_>>())
            .unwrap_or_default();
        let msg = windows_update_wua_install_all(&ids)?;
        let _ = windows_update_apply("check");
        Ok(format!("{msg} ; {}", windows_update_summary()))
    } else if c == "open" {
        #[cfg(windows)]
        {
            let _ = crate::hidden_command("cmd")
                .args(["/C", "start", "", "ms-settings:windowsupdate"])
                .status();
        }
        Ok(format!(
            "opened_system_windows_update_page ; {}",
            windows_update_summary()
        ))
    } else {
        Err(DomainError::ValidationFailed(format!(
            "未知 Windows 更新命令 '{cmd}'（支持 check / scan / install:<UpdateID> / install_all / refresh / open）"
        )))
    }
}


pub fn recovery_reset_open(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim().to_ascii_lowercase();
    if c.is_empty() || c == "idle" || c == "ready" || c == "refresh" {
        return Ok("idle".into());
    }
    if c == "open" || c == "open_wizard" || c == "confirm_open" {
        #[cfg(windows)]
        {
            // Never execute systemreset / factory reset here.
            let _ = crate::hidden_command("cmd")
                .args(["/C", "start", "", "ms-settings:recovery"])
                .status()
                .map_err(|e| DomainError::ProviderError(format!("打开恢复页失败: {e}")))?;
            return Ok("opened_system_recovery_page".into());
        }
        #[cfg(not(windows))]
        {
            return Ok("opened_system_recovery_page".into());
        }
    }
    if c.contains("reset") && c != "open" {
        return Err(DomainError::ValidationFailed(
            "拒绝在应用内直接重置此电脑；仅支持 open 打开系统恢复页".into(),
        ));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知重置命令 '{cmd}'（仅支持 open）"
    )))
}

/// Promote or hide a tray icon via NotifyIconSettings\*\IsPromoted.
/// Commands: refresh|promote:<keyOrExe>|overflow:<keyOrExe>|promote_all|overflow_all
pub fn taskbar_overflow_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    let lower = c.to_ascii_lowercase();
    if lower.is_empty()
        || lower == "refresh"
        || lower == "list"
        || lower == "idle"
        || lower == "ready"
    {
        return Ok(taskbar_overflow_summary());
    }
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let root = hkcu
            .open_subkey_with_flags(r"Control Panel\NotifyIconSettings", KEY_READ | KEY_WRITE)
            .map_err(|e| DomainError::ProviderError(format!("打开 NotifyIconSettings 失败: {e}")))?;

        let set_promoted = |key_name: &str, promoted: bool| -> Result<(), DomainError> {
            let sub = root
                .open_subkey_with_flags(key_name, KEY_READ | KEY_WRITE)
                .map_err(|e| {
                    DomainError::ProviderError(format!("打开托盘图标键失败 {key_name}: {e}"))
                })?;
            sub.set_value("IsPromoted", &(if promoted { 1u32 } else { 0u32 }))
                .map_err(|e| DomainError::ProviderError(format!("写入 IsPromoted 失败: {e}")))?;
            Ok(())
        };

        let match_key = |needle: &str| -> Result<Vec<String>, DomainError> {
            let n = needle.trim().to_ascii_lowercase();
            if n.is_empty() {
                return Err(DomainError::ValidationFailed("托盘图标标识不能为空".into()));
            }
            let mut hits = Vec::new();
            for key_name in root.enum_keys().flatten() {
                let exe = root
                    .open_subkey(&key_name)
                    .ok()
                    .and_then(|s| s.get_value::<String, _>("ExecutablePath").ok())
                    .unwrap_or_default();
                let short = std::path::Path::new(&exe)
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if key_name.to_ascii_lowercase() == n
                    || short == n
                    || exe.to_ascii_lowercase().contains(&n)
                    || short.contains(&n)
                {
                    hits.push(key_name);
                }
            }
            if hits.is_empty() {
                return Err(DomainError::ValidationFailed(format!(
                    "未找到托盘图标 '{needle}'（先 refresh 查看列表）"
                )));
            }
            Ok(hits)
        };

        if lower == "promote_all" || lower == "overflow_all" {
            let promoted = lower == "promote_all";
            let mut n = 0u32;
            for key_name in root.enum_keys().flatten() {
                set_promoted(&key_name, promoted)?;
                n += 1;
            }
            return Ok(format!(
                "ok; {}={n}; {}",
                if promoted { "promoted" } else { "overflow" },
                taskbar_overflow_summary()
            ));
        }
        if let Some(rest) = c.strip_prefix("promote:") {
            let keys = match_key(rest)?;
            for k in &keys {
                set_promoted(k, true)?;
            }
            return Ok(format!(
                "ok; promoted={}; {}",
                keys.join(","),
                taskbar_overflow_summary()
            ));
        }
        if let Some(rest) = c.strip_prefix("overflow:") {
            let keys = match_key(rest)?;
            for k in &keys {
                set_promoted(k, false)?;
            }
            return Ok(format!(
                "ok; overflow={}; {}",
                keys.join(","),
                taskbar_overflow_summary()
            ));
        }
        return Err(DomainError::ValidationFailed(format!(
            "未知托盘命令 '{cmd}'（支持 refresh|promote:<exe>|overflow:<exe>|promote_all|overflow_all）"
        )));
    }
    #[cfg(not(windows))]
    {
        let _ = c;
        Ok(format!("tray_icons sandbox applied cmd={cmd}"))
    }
}

/// Apply video playback registry toggles.
/// Commands: refresh|enhance:on|enhance:off|hdr:on|hdr:off|lowres:on|lowres:off
pub fn video_playback_summary() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let key = hkcu
            .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\VideoSettings")
            .ok();
        let enhance = key
            .as_ref()
            .and_then(|k| k.get_value::<u32, _>("EnableAutoEnhanceVideo").ok())
            .unwrap_or(0);
        let hdr = key
            .as_ref()
            .and_then(|k| k.get_value::<u32, _>("EnableHDRForMediaPlayback").ok())
            .unwrap_or(0);
        let lowres = key
            .as_ref()
            .and_then(|k| k.get_value::<u32, _>("AllowLowResolution").ok())
            .unwrap_or(0);
        format!("video_playback: enhance={enhance} hdr={hdr} lowres={lowres}")
    }
    #[cfg(not(windows))]
    {
        "video_playback: enhance=0 hdr=0 lowres=0 (sandbox)".into()
    }
}

pub fn video_playback_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    let lower = c.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "idle" || lower == "ready" {
        return Ok(video_playback_summary());
    }
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu
            .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\VideoSettings")
            .map_err(|e| DomainError::ProviderError(format!("打开 VideoSettings 失败: {e}")))?;
        let set = |name: &str, on: bool| -> Result<(), DomainError> {
            key.set_value(name, &(if on { 1u32 } else { 0u32 }))
                .map_err(|e| DomainError::ProviderError(format!("写入 {name} 失败: {e}")))
        };
        match lower.as_str() {
            "enhance:on" => set("EnableAutoEnhanceVideo", true)?,
            "enhance:off" => set("EnableAutoEnhanceVideo", false)?,
            "hdr:on" => set("EnableHDRForMediaPlayback", true)?,
            "hdr:off" => set("EnableHDRForMediaPlayback", false)?,
            "lowres:on" => set("AllowLowResolution", true)?,
            "lowres:off" => set("AllowLowResolution", false)?,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "未知视频播放命令 '{cmd}'（支持 enhance:on/off|hdr:on/off|lowres:on/off|refresh）"
                )));
            }
        }
        Ok(format!("ok; {}; {}", lower, video_playback_summary()))
    }
    #[cfg(not(windows))]
    {
        Ok(format!("ok; {lower}; {}", video_playback_summary()))
    }
}

/// Read-only apps-for-websites associations (no UserChoice mutation).
pub fn apps_for_websites_summary() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let mut hosts = Vec::new();
        let base = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";
        if let Ok(root) = hkcu.open_subkey(base) {
            for pkg in root.enum_keys().flatten().take(80) {
                if let Ok(hosting) =
                    root.open_subkey(format!("{pkg}\\AppUrlAssociationsHosting"))
                {
                    for host in hosting.enum_keys().flatten().take(20) {
                        hosts.push(format!("{host}=>{pkg}"));
                        if hosts.len() >= 24 {
                            break;
                        }
                    }
                }
                if hosts.len() >= 24 {
                    break;
                }
            }
        }
        if let Ok(url) =
            hkcu.open_subkey(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations")
        {
            for proto in url.enum_keys().flatten().take(12) {
                if let Ok(uc) = url.open_subkey(format!("{proto}\\UserChoice")) {
                    if let Ok(prog) = uc.get_value::<String, _>("ProgId") {
                        hosts.push(format!("url:{proto}=>{prog}"));
                    }
                }
            }
        }
        if hosts.is_empty() {
            "apps_for_websites: (none found; associations may be empty)".into()
        } else {
            format!(
                "apps_for_websites count={} | {}",
                hosts.len(),
                hosts.join(" || ")
            )
        }
    }
    #[cfg(not(windows))]
    {
        "apps_for_websites count=1 | example.com=>Sandbox.App (sandbox)".into()
    }
}

/// Workplace / Azure AD join status (read-only).
pub fn work_school_summary() -> String {
    #[cfg(windows)]
    {
        let output = crate::hidden_command("dsregcmd").arg("/status").output();
        match output {
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stdout);
                let mut azure = "unknown";
                let mut domain = "unknown";
                let mut workplace = "unknown";
                let mut tenant = String::new();
                for line in text.lines() {
                    let t = line.trim();
                    if let Some(rest) = t.strip_prefix("AzureAdJoined") {
                        azure = if rest.contains("YES") { "yes" } else { "no" };
                    } else if let Some(rest) = t.strip_prefix("DomainJoined") {
                        domain = if rest.contains("YES") { "yes" } else { "no" };
                    } else if let Some(rest) = t.strip_prefix("WorkplaceJoined") {
                        workplace = if rest.contains("YES") { "yes" } else { "no" };
                    } else if let Some(rest) = t.strip_prefix("TenantName") {
                        tenant = rest.trim().trim_start_matches(':').trim().to_string();
                    } else if tenant.is_empty() {
                        if let Some(rest) = t.strip_prefix("TenantId") {
                            tenant = rest.trim().trim_start_matches(':').trim().to_string();
                        }
                    }
                }
                format!(
                    "work_school: azure={azure} domain={domain} workplace={workplace} tenant='{tenant}'"
                )
            }
            Err(_) => {
                use winreg::enums::*;
                use winreg::RegKey;
                let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
                let aad = hklm
                    .open_subkey(r"SYSTEM\CurrentControlSet\Control\CloudDomainJoin\JoinInfo")
                    .ok()
                    .map(|k| k.enum_keys().flatten().next().is_some())
                    .unwrap_or(false);
                format!(
                    "work_school: azure={} domain=unknown workplace=unknown tenant='' (dsregcmd unavailable)",
                    if aad { "yes" } else { "no" }
                )
            }
        }
    }
    #[cfg(not(windows))]
    {
        "work_school: azure=no domain=no workplace=no tenant='' (sandbox)".into()
    }
}

/// BitLocker / device encryption status via manage-bde (read-only; never mutates).
pub fn device_encryption_summary() -> String {
    #[cfg(windows)]
    {
        let output = crate::hidden_command("manage-bde")
            .args(["-status"])
            .output();
        match output {
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stdout);
                if text.trim().is_empty() {
                    let err = String::from_utf8_lossy(&o.stderr);
                    return format!(
                        "device_encryption: manage-bde empty stdout; stderr={}",
                        err.chars().take(160).collect::<String>()
                    );
                }
                let mut parts = Vec::new();
                let mut volume = String::new();
                let mut conversion = String::new();
                let mut pct = String::new();
                let mut method = String::new();
                for line in text.lines() {
                    let t = line.trim();
                    if t.starts_with("Volume ") || t.starts_with("卷") {
                        if !volume.is_empty() {
                            parts.push(format!(
                                "{volume} conversion='{conversion}' pct='{pct}' method='{method}'"
                            ));
                        }
                        volume = t.to_string();
                        conversion.clear();
                        pct.clear();
                        method.clear();
                    } else if t.contains("Conversion Status")
                        || t.contains("转换状态")
                        || t.contains("Conversion status")
                    {
                        conversion = t.split(':').nth(1).unwrap_or("").trim().to_string();
                    } else if t.contains("Percentage") || t.contains("已加密百分比") {
                        pct = t.split(':').nth(1).unwrap_or("").trim().to_string();
                    } else if t.contains("Encryption Method") || t.contains("加密方法") {
                        method = t.split(':').nth(1).unwrap_or("").trim().to_string();
                    }
                }
                if !volume.is_empty() {
                    parts.push(format!(
                        "{volume} conversion='{conversion}' pct='{pct}' method='{method}'"
                    ));
                }
                if parts.is_empty() {
                    format!(
                        "device_encryption: raw={}",
                        text.chars().take(240).collect::<String>().replace('\n', " | ")
                    )
                } else {
                    format!("device_encryption: {}", parts.join(" || "))
                }
            }
            Err(e) => format!("device_encryption: manage-bde unavailable ({e})"),
        }
    }
    #[cfg(not(windows))]
    {
        "device_encryption: C: conversion='Fully Decrypted' pct='0.0%' method='None' (sandbox)".into()
    }
}

/// Local users with active/disabled hint.
pub fn other_users_summary() -> String {
    #[cfg(windows)]
    {
        let list = crate::hidden_command("net").arg("user").output();
        let names: Vec<String> = match list {
            Ok(o) if o.status.success() => {
                let text = String::from_utf8_lossy(&o.stdout);
                let mut names = Vec::new();
                for line in text.lines().skip(4) {
                    let line = line.trim();
                    if line.is_empty()
                        || line.starts_with("---")
                        || line.contains("命令成功")
                        || line.contains("The command completed")
                    {
                        continue;
                    }
                    for part in line.split_whitespace() {
                        if !part.is_empty() {
                            names.push(part.to_string());
                        }
                    }
                }
                names
            }
            _ => Vec::new(),
        };
        if names.is_empty() {
            return "other_users: (none)".into();
        }
        let mut rows = Vec::new();
        for name in names.into_iter().take(24) {
            let detail = crate::hidden_command("net")
                .args(["user", &name])
                .output();
            let active = match detail {
                Ok(o) => {
                    let t = String::from_utf8_lossy(&o.stdout).to_ascii_lowercase();
                    if (t.contains("account active") && t.contains("no"))
                        || (t.contains("帐户启用") && t.contains("否"))
                        || (t.contains("帐户激活") && t.contains("否"))
                    {
                        "off"
                    } else {
                        "on"
                    }
                }
                Err(_) => "?",
            };
            rows.push(format!("{active}|{name}"));
        }
        format!("other_users ({}): {}", rows.len(), rows.join(" || "))
    }
    #[cfg(not(windows))]
    {
        "other_users (2): on|SandboxUser || off|DisabledUser (sandbox)".into()
    }
}

pub fn other_users_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    let lower = c.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" {
        return Ok(other_users_summary());
    }
    let (enable, user) = if let Some(rest) = c.strip_prefix("active:") {
        (true, rest.trim())
    } else if let Some(rest) = c.strip_prefix("enable:") {
        (true, rest.trim())
    } else if let Some(rest) = c.strip_prefix("disable:") {
        (false, rest.trim())
    } else {
        return Err(DomainError::ValidationFailed(format!(
            "未知其他用户命令 '{cmd}'（支持 refresh|active:<user>|disable:<user>）"
        )));
    };
    if user.is_empty() {
        return Err(DomainError::ValidationFailed("用户名不能为空".into()));
    }
    if user.contains('|')
        || user.contains('&')
        || user.contains(' ')
        || user.contains('"')
        || user.contains('/')
    {
        return Err(DomainError::ValidationFailed("用户名含非法字符".into()));
    }
    let current = std::env::var("USERNAME").unwrap_or_default();
    if !enable && current.eq_ignore_ascii_case(user) {
        return Err(DomainError::ValidationFailed(
            "拒绝禁用当前登录用户".into(),
        ));
    }
    #[cfg(windows)]
    {
        let flag = if enable { "/active:yes" } else { "/active:no" };
        let out = crate::hidden_command("net")
            .args(["user", user, flag])
            .output()
            .map_err(|e| DomainError::ProviderError(format!("net user 失败: {e}")))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            return Err(DomainError::ProviderError(format!(
                "net user {user} {flag} 失败: {} {}",
                err.trim(),
                stdout.trim()
            )));
        }
        Ok(format!(
            "ok; {}={user}; {}",
            if enable { "enabled" } else { "disabled" },
            other_users_summary()
        ))
    }
    #[cfg(not(windows))]
    {
        Ok(format!(
            "ok; {}={user}; {}",
            if enable { "enabled" } else { "disabled" },
            other_users_summary()
        ))
    }
}

/// Ethernet/Wi-Fi metered connection via DefaultMediaCost (2=metered, 1=unmetered).
pub fn metered_connection_summary() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let key = hklm
            .open_subkey(
                r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\NetworkList\DefaultMediaCost",
            )
            .ok();
        let ethernet = key
            .as_ref()
            .and_then(|k| k.get_value::<u32, _>("Ethernet").ok())
            .unwrap_or(1);
        let wifi = key
            .as_ref()
            .and_then(|k| k.get_value::<u32, _>("WiFi").ok())
            .unwrap_or(1);
        let g3 = key
            .as_ref()
            .and_then(|k| k.get_value::<u32, _>("3G").ok())
            .unwrap_or(2);
        let g4 = key
            .as_ref()
            .and_then(|k| k.get_value::<u32, _>("4G").ok())
            .unwrap_or(2);
        format!(
            "metered: ethernet={ethernet} wifi={wifi} 3g={g3} 4g={g4} (2=metered,1=unmetered)"
        )
    }
    #[cfg(not(windows))]
    {
        "metered: ethernet=1 wifi=1 3g=2 4g=2 (sandbox)".into()
    }
}

pub fn metered_connection_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    let lower = c.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "idle" {
        return Ok(metered_connection_summary());
    }
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let (key, _) = hklm
            .create_subkey(
                r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\NetworkList\DefaultMediaCost",
            )
            .map_err(|e| {
                DomainError::ProviderError(format!(
                    "打开 DefaultMediaCost 失败（通常需要管理员）: {e}"
                ))
            })?;
        let set = |name: &str, metered: bool| -> Result<(), DomainError> {
            key.set_value(name, &(if metered { 2u32 } else { 1u32 }))
                .map_err(|e| DomainError::ProviderError(format!("写入 {name} 失败: {e}")))
        };
        match lower.as_str() {
            "ethernet:metered" | "ethernet:on" => set("Ethernet", true)?,
            "ethernet:unmetered" | "ethernet:off" => set("Ethernet", false)?,
            "wifi:metered" | "wifi:on" => set("WiFi", true)?,
            "wifi:unmetered" | "wifi:off" => set("WiFi", false)?,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "未知按流量计费命令 '{cmd}'（支持 ethernet:metered/unmetered|wifi:metered/unmetered|refresh）"
                )));
            }
        }
        Ok(format!("ok; {lower}; {}", metered_connection_summary()))
    }
    #[cfg(not(windows))]
    {
        Ok(format!("ok; {lower}; {}", metered_connection_summary()))
    }
}

/// Energy saver threshold via powercfg (DC).
pub fn battery_saver_summary() -> String {
    #[cfg(windows)]
    {
        let out = crate::hidden_command("powercfg")
            .args(["/query", "SCHEME_CURRENT", "SUB_ENERGYSAVER"])
            .output();
        match out {
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stdout);
                let mut dc = String::new();
                let mut ac = String::new();
                for line in text.lines() {
                    let t = line.trim();
                    if t.contains("Current DC Power Setting Index")
                        || t.contains("当前直流电源设置索引")
                    {
                        dc = t.split(':').nth(1).unwrap_or("").trim().to_string();
                    } else if t.contains("Current AC Power Setting Index")
                        || t.contains("当前交流电源设置索引")
                    {
                        ac = t.split(':').nth(1).unwrap_or("").trim().to_string();
                    }
                }
                use winreg::enums::*;
                use winreg::RegKey;
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                let engaged = hkcu
                    .open_subkey(r"Control Panel\BatterySaver")
                    .ok()
                    .and_then(|k| k.get_value::<u32, _>("BatterySaverEngaged").ok())
                    .or_else(|| {
                        hkcu.open_subkey(
                            r"Software\Microsoft\Windows\CurrentVersion\BatterySaver",
                        )
                        .ok()
                        .and_then(|k| k.get_value::<u32, _>("Engaged").ok())
                    });
                format!(
                    "battery_saver: dc_index='{dc}' ac_index='{ac}' engaged={} note=threshold_via_powercfg",
                    engaged
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "?".into())
                )
            }
            Err(e) => format!("battery_saver: powercfg unavailable ({e})"),
        }
    }
    #[cfg(not(windows))]
    {
        "battery_saver: dc_index='0x00000032' ac_index='0x00000000' engaged=0 (sandbox)".into()
    }
}

pub fn battery_saver_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    let lower = c.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "idle" {
        return Ok(battery_saver_summary());
    }
    if let Some(rest) = lower.strip_prefix("threshold:") {
        let pct: u32 = rest.parse().map_err(|_| {
            DomainError::ValidationFailed("threshold 须为 0-100 整数".into())
        })?;
        if pct > 100 {
            return Err(DomainError::ValidationFailed("threshold 须为 0-100".into()));
        }
        #[cfg(windows)]
        {
            let status = crate::hidden_command("powercfg")
                .args([
                    "/setdcvalueindex",
                    "SCHEME_CURRENT",
                    "SUB_ENERGYSAVER",
                    "ESBATTTHRESHOLD",
                    &pct.to_string(),
                ])
                .status()
                .map_err(|e| DomainError::ProviderError(format!("powercfg 失败: {e}")))?;
            if !status.success() {
                return Err(DomainError::ProviderError(
                    "powercfg setdcvalueindex ESBATTTHRESHOLD 失败".into(),
                ));
            }
            let _ = crate::hidden_command("powercfg")
                .args(["/setactive", "SCHEME_CURRENT"])
                .status();
            return Ok(format!("ok; threshold={pct}; {}", battery_saver_summary()));
        }
        #[cfg(not(windows))]
        {
            return Ok(format!("ok; threshold={pct}; {}", battery_saver_summary()));
        }
    }
    Err(DomainError::ValidationFailed(format!(
        "未知电池节省命令 '{cmd}'（支持 refresh|threshold:0-100）"
    )))
}

// -------------------- Language capabilities (DISM) --------------------

fn run_dism(args: &[&str]) -> Result<String, DomainError> {
    let output = crate::hidden_command("dism.exe")
        .args(args)
        .output()
        .map_err(|e| DomainError::ProviderError(format!("启动 DISM 失败: {e}")))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !output.status.success() {
        let detail = if !stderr.is_empty() { stderr } else if !stdout.is_empty() { stdout } else {
            format!("exit={:?}", output.status.code())
        };
        return Err(DomainError::ProviderError(format!(
            "dism {} 失败: {detail}",
            args.join(" ")
        )));
    }
    Ok(stdout)
}

fn parse_language_capabilities(dism_out: &str) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    let mut current: Option<String> = None;
    let mut state = String::new();
    for line in dism_out.lines() {
        let t = line.trim();
        let lower = t.to_ascii_lowercase();
        if lower.starts_with("capability identity") || lower.starts_with("功能标识") || lower.starts_with("功能标识符") {
            if let Some(name) = current.take() {
                rows.push((name, state.clone()));
            }
            if let Some(rest) = t.split(':').nth(1) {
                current = Some(rest.trim().to_string());
                state = "unknown".into();
            }
        } else if lower.starts_with("state") || lower.starts_with("状态") {
            if let Some(rest) = t.split(':').nth(1) {
                state = rest.trim().to_string();
            }
        }
    }
    if let Some(name) = current {
        rows.push((name, state));
    }
    rows
        .into_iter()
        .filter(|(n, _)| n.to_ascii_lowercase().contains("language."))
        .collect()
}

/// List installed/available language capabilities via DISM; fall back to registry languages.
pub fn language_features_detailed() -> String {
    let base = language_features_summary();
    match run_dism(&["/online", "/get-capabilities", "/limitaccess"]) {
        Ok(out) => {
            let rows = parse_language_capabilities(&out);
            if rows.is_empty() {
                format!("{base} ; dism_caps=(none_or_unparsed)")
            } else {
                let installed: Vec<String> = rows
                    .iter()
                    .filter(|(_, s)| {
                        let l = s.to_ascii_lowercase();
                        l.contains("installed") || l.contains("已安装")
                    })
                    .map(|(n, s)| format!("{n}|{s}"))
                    .take(24)
                    .collect();
                let available: Vec<String> = rows
                    .iter()
                    .filter(|(_, s)| {
                        let l = s.to_ascii_lowercase();
                        l.contains("not present") || l.contains("未安装") || l.contains("absent")
                    })
                    .map(|(n, _)| n.clone())
                    .take(12)
                    .collect();
                format!(
                    "{base} ; dism_installed=[{}] ; dism_sample_absent=[{}]",
                    installed.join(" || "),
                    available.join(" || ")
                )
            }
        }
        Err(e) => format!("{base} ; dism_error={e}"),
    }
}

/// Commands: refresh|idle | install:<CapabilityName> | remove:<CapabilityName>
pub fn language_features_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    let lower = c.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "idle" || lower == "list" {
        return Ok(language_features_detailed());
    }
    if let Some(name) = c.strip_prefix("install:") {
        let name = name.trim();
        if name.is_empty() {
            return Err(DomainError::ValidationFailed("install: 后需要 Capability 名称".into()));
        }
        if !name.to_ascii_lowercase().contains("language.") {
            return Err(DomainError::ValidationFailed(
                "仅允许安装 Language.* 功能包，拒绝其他 Capability".into(),
            ));
        }
        let _ = run_dism(&[
            "/online",
            "/add-capability",
            &format!("/capabilityname:{name}"),
            "/limitaccess",
        ])?;
        return Ok(format!("ok; installed={name}; {}", language_features_detailed()));
    }
    if let Some(name) = c.strip_prefix("remove:") {
        let name = name.trim();
        if name.is_empty() {
            return Err(DomainError::ValidationFailed("remove: 后需要 Capability 名称".into()));
        }
        if !name.to_ascii_lowercase().contains("language.") {
            return Err(DomainError::ValidationFailed(
                "仅允许移除 Language.* 功能包，拒绝其他 Capability".into(),
            ));
        }
        let _ = run_dism(&[
            "/online",
            "/remove-capability",
            &format!("/capabilityname:{name}"),
        ])?;
        return Ok(format!("ok; removed={name}; {}", language_features_detailed()));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知语言功能命令 '{cmd}'（支持 refresh|install:<Capability>|remove:<Capability>）"
    )))
}

/// Probe for a Windows data-limit registry value if present; otherwise session counters only.
pub fn data_usage_detailed() -> String {
    let base = data_usage_summary();
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut limit_bits = Vec::new();
    // Known-ish locations used by some Windows builds / Settings pages.
    let probes = [
        r"Software\Microsoft\Windows\CurrentVersion\Connectivity",
        r"Software\Microsoft\Windows\CurrentVersion\NetworkUsage",
        r"Software\Microsoft\DusmSvc",
    ];
    for path in probes {
        if let Ok(key) = hkcu.open_subkey(path) {
            for name in [
                "DataLimitInMB",
                "LimitInMB",
                "MonthlyLimit",
                "DataLimit",
            ] {
                if let Ok(v) = key.get_value::<u32, _>(name) {
                    limit_bits.push(format!("HKCU\\{}\\{}={}", path, name, v));
                }
            }
        }
    }
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(key) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\NetworkList\DefaultMediaCost") {
        for media in ["Ethernet", "WiFi", "3G", "4G", "5G"] {
            if let Ok(v) = key.get_value::<u32, _>(media) {
                limit_bits.push(format!("DefaultMediaCost.{media}={v}"));
            }
        }
    }
    if limit_bits.is_empty() {
        format!("{base} ; limit_registry=(none_found) ; note=no_verifiable_writable_limit")
    } else {
        format!("{base} ; limit_probe=[{}] ; note=probe_only_no_write", limit_bits.join(" || "))
    }
}

/// Adaptive brightness Enable DWORD when present and readable.
pub fn adaptive_brightness_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\AdaptiveBrightness";
    let Ok(key) = hklm.open_subkey(path) else {
        return "adaptive_brightness: key_missing ; cabc=oem_specific".into();
    };
    let enable = key.get_value::<u32, _>("Enabled").or_else(|_| key.get_value::<u32, _>("Enable"));
    match enable {
        Ok(v) => format!("adaptive_brightness: Enabled={v} ; note=sensor_adaptive_not_content_cabc"),
        Err(_) => "adaptive_brightness: Enabled=(absent) ; cabc=oem_specific".into(),
    }
}

pub fn adaptive_brightness_apply(on: bool) -> Result<String, DomainError> {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\AdaptiveBrightness";
    let (key, _) = hklm
        .create_subkey(path)
        .map_err(|e| DomainError::ProviderError(format!("打开 AdaptiveBrightness 失败: {e}")))?;
    let v = if on { 1u32 } else { 0u32 };
    key.set_value("Enabled", &v)
        .map_err(|e| DomainError::ProviderError(format!("写入 Enabled 失败: {e}")))?;
    // Read back
    let after = key.get_value::<u32, _>("Enabled").unwrap_or(v);
    if after != v {
        return Err(DomainError::ProviderError(
            "已写入自适应亮度，但读回值不匹配".into(),
        ));
    }
    Ok(format!("ok; Enabled={after}; {}", adaptive_brightness_summary()))
}

pub fn additional_clocks_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut parts = Vec::new();
    for idx in ["1", "2"] {
        let path = format!(r"Control Panel\TimeDate\AdditionalClocks\{idx}");
        if let Ok(key) = hkcu.open_subkey(&path) {
            let enable = key.get_value::<u32, _>("Enable").unwrap_or(0);
            let name = key.get_value::<String, _>("DisplayName").unwrap_or_default();
            let tz = key.get_value::<u32, _>("TzIndex").unwrap_or(0);
            parts.push(format!("clock{idx}:enable={enable},name={name},tz={tz}"));
        } else {
            parts.push(format!("clock{idx}:absent"));
        }
    }
    format!("additional_clocks: {}", parts.join(" || "))
}

pub fn additional_clocks_apply(spec: &str) -> Result<String, DomainError> {
    // Format: <1|2>:<0|1>:<DisplayName>:<TzIndex>
    let parts: Vec<&str> = spec.splitn(4, ':').collect();
    if parts.len() < 4 {
        return Err(DomainError::ValidationFailed(
            "格式: <1|2>:<0|1>:<显示名>:<TzIndex>".into(),
        ));
    }
    let idx = parts[0];
    if idx != "1" && idx != "2" {
        return Err(DomainError::ValidationFailed("时钟序号只能是 1 或 2".into()));
    }
    let enable: u32 = parts[1]
        .parse()
        .map_err(|_| DomainError::ValidationFailed("enable 须为 0 或 1".into()))?;
    if enable > 1 {
        return Err(DomainError::ValidationFailed("enable 须为 0 或 1".into()));
    }
    let name = parts[2];
    let tz: u32 = parts[3]
        .parse()
        .map_err(|_| DomainError::ValidationFailed("TzIndex 须为整数".into()))?;
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = format!(r"Control Panel\TimeDate\AdditionalClocks\{idx}");
    let (key, _) = hkcu
        .create_subkey(&path)
        .map_err(|e| DomainError::ProviderError(format!("创建附加时钟键失败: {e}")))?;
    key.set_value("Enable", &enable)
        .map_err(|e| DomainError::ProviderError(e.to_string()))?;
    key.set_value("DisplayName", &name)
        .map_err(|e| DomainError::ProviderError(e.to_string()))?;
    key.set_value("TzIndex", &tz)
        .map_err(|e| DomainError::ProviderError(e.to_string()))?;
    Ok(format!("ok; {}", additional_clocks_summary()))
}

pub fn computer_name_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let configured = hklm
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\ComputerName\ComputerName")
        .ok()
        .and_then(|k| k.get_value::<String, _>("ComputerName").ok())
        .unwrap_or_else(|| "(unknown)".into());
    let active = hklm
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\ComputerName\ActiveComputerName")
        .ok()
        .and_then(|k| k.get_value::<String, _>("ComputerName").ok())
        .unwrap_or_else(|| "(unknown)".into());
    let reboot_pending = !configured.eq_ignore_ascii_case(&active);
    format!(
        "computer_name: active={active} ; configured={configured} ; reboot_pending={}",
        if reboot_pending { "yes" } else { "no" }
    )
}

/// Validate a Windows computer / NetBIOS-ish hostname.
fn validate_computer_name(raw: &str) -> Result<String, DomainError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(DomainError::ValidationFailed("计算机名不能为空".into()));
    }
    if s.len() > 15 {
        return Err(DomainError::ValidationFailed(
            "计算机名最长 15 个字符（NetBIOS 限制）".into(),
        ));
    }
    if s.starts_with('-') || s.ends_with('-') {
        return Err(DomainError::ValidationFailed(
            "计算机名不能以连字符开头或结尾".into(),
        ));
    }
    if !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(DomainError::ValidationFailed(
            "计算机名仅允许字母、数字与连字符".into(),
        ));
    }
    Ok(s.to_string())
}

/// Managed rename. Commands: refresh | rename:<NewName> | <NewName>
/// Uses Rename-Computer without -Restart; reboot is required for the new name
/// to become active. Never reboots the machine from this path.
pub fn computer_name_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let lower = raw.to_ascii_lowercase();
    if lower.is_empty()
        || lower == "refresh"
        || lower == "idle"
        || lower == "ready"
        || lower == "list"
    {
        return Ok(computer_name_summary());
    }
    let new_name = if let Some(rest) = raw.strip_prefix("rename:") {
        validate_computer_name(rest)?
    } else if lower.starts_with("rename") {
        return Err(DomainError::ValidationFailed(
            "格式: rename:<新计算机名>（例如 rename:DESKTOP-ABC）".into(),
        ));
    } else {
        validate_computer_name(raw)?
    };

    let before = computer_name_summary();
    let active = before
        .split("active=")
        .nth(1)
        .and_then(|s| s.split(';').next())
        .unwrap_or("")
        .trim()
        .to_string();
    let configured = before
        .split("configured=")
        .nth(1)
        .and_then(|s| s.split(';').next())
        .unwrap_or("")
        .trim()
        .to_string();
    if active.eq_ignore_ascii_case(&new_name) && configured.eq_ignore_ascii_case(&new_name) {
        return Ok(format!("ok; unchanged; {before}"));
    }

    let ps_name = new_name.replace('\'', "''");
    let script = format!(
        "Rename-Computer -NewName '{ps_name}' -Force -ErrorAction Stop; 'renamed'"
    );
    let out = run_powershell(&script)?;
    let after = computer_name_summary();
    let after_l = after.to_ascii_lowercase();
    let want = new_name.to_ascii_lowercase();
    if !after_l.contains(&format!("configured={want}"))
        && !after_l.contains(&format!("active={want}"))
    {
        return Err(DomainError::ProviderError(format!(
            "Rename-Computer 已返回，但注册表未看到新名称 '{new_name}'. ps={out}; after={after}"
        )));
    }
    Ok(format!(
        "ok; renamed_to={new_name}; reboot_required=yes; before=[{before}]; {after}; ps={}",
        out.chars().take(120).collect::<String>()
    ))
}

pub fn passkeys_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut hints: Vec<String> = Vec::new();
    let mut listed: Vec<String> = Vec::new();

    if let Ok(webauthn) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\WebAuthn") {
        hints.push("WebAuthn_key=present".into());
        for (i, name) in webauthn.enum_keys().flatten().take(40).enumerate() {
            let safe: String = name
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            listed.push(format!("webauthn_key{i}={safe}"));
        }
        for (i, (name, _)) in webauthn.enum_values().flatten().take(20).enumerate() {
            let safe: String = name
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            listed.push(format!("webauthn_val{i}={safe}"));
        }
    }
    if hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Authentication\LogonUI\UserTile")
        .is_ok()
    {
        hints.push("UserTile=present".into());
    }
    let ngc = std::path::Path::new(
        r"C:\Windows\ServiceProfiles\LocalService\AppData\Local\Microsoft\Ngc",
    );
    if ngc.exists() {
        hints.push("Ngc_container=present".into());
        if let Ok(rd) = std::fs::read_dir(ngc) {
            let n = rd.filter_map(|e| e.ok()).count();
            listed.push(format!("ngc_entries={n}"));
        } else {
            listed.push("ngc_entries=unreadable".into());
        }
    }

    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    if !local.is_empty() {
        let packages = std::path::PathBuf::from(&local).join("Packages");
        if let Ok(rd) = std::fs::read_dir(packages) {
            for ent in rd.flatten().take(400) {
                let name = ent.file_name().to_string_lossy().to_string();
                let l = name.to_lowercase();
                if l.contains("microsoft.windows.cloudexperience")
                    || l.contains("microsoft.aad.brokerplugin")
                    || l.contains("microsoft.accountscontrol")
                {
                    listed.push(format!("pkg={name}"));
                }
            }
        }
    }

    if hints.is_empty() && listed.is_empty() {
        "passkeys: clues=(none) listed=(none) ; manage_via=ms-settings:signinoptions ; note=no_create_delete_in_app"
            .into()
    } else {
        let hints_s = if hints.is_empty() {
            "clues=(none)".to_string()
        } else {
            hints.join(" || ")
        };
        let listed_s = if listed.is_empty() {
            "(none)".to_string()
        } else {
            listed.into_iter().take(24).collect::<Vec<_>>().join(" || ")
        };
        format!(
            "passkeys: {hints_s} ; listed=[{listed_s}] ; manage_via=ms-settings:signinoptions ; note=no_create_delete_in_app"
        )
    }
}

pub fn local_account_emphasis_raw() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    hkcu.open_subkey(r"Software\Rudderset")
        .ok()
        .and_then(|k| k.get_value::<String, _>("LocalAccountEmphasis").ok())
        .or_else(|| {
            hkcu.open_subkey(r"Software\NewSettings")
                .ok()
                .and_then(|k| k.get_value::<String, _>("LocalAccountEmphasis").ok())
        })
        .unwrap_or_else(|| "local_visible".into())
}

/// Local account / MSA identity summary for「你的信息」— no cloud wizard.
pub fn your_info_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let user = std::env::var("USERNAME").unwrap_or_else(|_| "(unknown)".into());
    let domain = std::env::var("USERDOMAIN").unwrap_or_default();
    let profile = std::env::var("USERPROFILE").unwrap_or_default();
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);

    let display = hkcu
        .open_subkey(r"Software\Microsoft\IdentityCRL\UserExtendedProperties")
        .ok()
        .and_then(|k| {
            k.enum_keys().flatten().next().and_then(|sub| {
                k.open_subkey(&sub)
                    .ok()
                    .and_then(|s| s.get_value::<String, _>("DisplayName").ok())
            })
        })
        .unwrap_or_default();

    let mut msa_hint = "msa=unknown".to_string();
    if let Ok(id) = hkcu.open_subkey(r"Software\Microsoft\IdentityCRL\StoredIdentities") {
        let keys: Vec<_> = id.enum_keys().flatten().take(5).collect();
        if keys.is_empty() {
            msa_hint = "msa=none_stored".into();
        } else {
            let safe: Vec<String> = keys
                .into_iter()
                .map(|k| {
                    k.chars()
                        .map(|c| {
                            if c.is_ascii_alphanumeric()
                                || c == '@'
                                || c == '.'
                                || c == '_'
                                || c == '-'
                            {
                                c
                            } else {
                                '_'
                            }
                        })
                        .collect()
                })
                .collect();
            msa_hint = format!("msa_identities={}", safe.join(","));
        }
    } else if hkcu
        .open_subkey(r"Software\Microsoft\IdentityCRL")
        .is_ok()
    {
        msa_hint = "msa=IdentityCRL_present".into();
    }

    let sid_hint = hklm
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList")
        .ok()
        .map(|root| {
            let mut hit = "(none)".to_string();
            for sid in root.enum_keys().flatten().take(64) {
                if let Ok(sub) = root.open_subkey(&sid) {
                    if let Ok(p) = sub.get_value::<String, _>("ProfileImagePath") {
                        if !profile.is_empty() && p.eq_ignore_ascii_case(&profile) {
                            hit = sid;
                            break;
                        }
                    }
                }
            }
            hit
        })
        .unwrap_or_else(|| "(unavailable)".into());

    let ui_emphasis = local_account_emphasis_raw();
    format!(
        "your_info: user={user} domain={domain} display='{display}' {msa_hint} sid={sid_hint} profile='{profile}' ui_emphasis={ui_emphasis} ; note=local_state_only_no_msa_wizard"
    )
}

/// App execution aliases under %LOCALAPPDATA%\\Microsoft\\WindowsApps.
pub fn app_execution_aliases_summary() -> String {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    if local.is_empty() {
        return "app_aliases: localappdata_missing ; note=list_only".into();
    }
    let dir = std::path::PathBuf::from(local)
        .join("Microsoft")
        .join("WindowsApps");
    if !dir.is_dir() {
        return format!(
            "app_aliases: dir_missing path={} ; note=list_only",
            dir.display()
        );
    }
    let mut names: Vec<String> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for ent in rd.flatten() {
            let path = ent.path();
            let fname = ent.file_name().to_string_lossy().to_string();
            if !fname.to_ascii_lowercase().ends_with(".exe") {
                continue;
            }
            if path.is_file() || path.is_symlink() {
                names.push(fname);
            }
        }
    }
    names.sort();
    names.dedup();
    if names.is_empty() {
        "app_aliases: (none) ; note=list_only_toggle_via_system".into()
    } else {
        format!(
            "app_aliases ({}): {} ; note=list_only_toggle_via_system",
            names.len(),
            names.iter().take(40).cloned().collect::<Vec<_>>().join(" || ")
        )
    }
}

pub fn app_execution_aliases_apply(cmd: &str) -> Result<String, DomainError> {
    let lower = cmd.trim().to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" {
        return Ok(app_execution_aliases_summary());
    }
    Err(DomainError::ValidationFailed(
        "应用执行别名目前仅支持 refresh 列出 WindowsApps 桩；启用/禁用仍走系统「应用执行别名」页（本地无稳定可验证写路径）".into(),
    ))
}

/// Human presence / 状态感知 consent store.
pub fn presence_sensing_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path =
        r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\humanPresence";
    let value = hkcu
        .open_subkey(path)
        .ok()
        .and_then(|k| k.get_value::<String, _>("Value").ok())
        .unwrap_or_else(|| "(absent)".into());
    format!("presence: consent={value} ; path=ConsentStore\\humanPresence")
}

pub fn presence_sensing_apply(on: bool) -> Result<String, DomainError> {
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path =
        r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\humanPresence";
    let (key, _) = hkcu
        .create_subkey(path)
        .map_err(|e| DomainError::ProviderError(format!("打开 humanPresence 失败: {e}")))?;
    let v = if on { "Allow" } else { "Deny" };
    key.set_value("Value", &v)
        .map_err(|e| DomainError::ProviderError(format!("写入 humanPresence Value 失败: {e}")))?;
    let after = key.get_value::<String, _>("Value").unwrap_or_default();
    if !after.eq_ignore_ascii_case(v) {
        return Err(DomainError::ProviderError(
            "已写入状态感知同意，但读回值不匹配".into(),
        ));
    }
    Ok(format!("ok; {}; {}", after, presence_sensing_summary()))
}

/// Linked devices / Phone Link related local clues — not the cloud pairing wizard.
pub fn linked_devices_summary() -> String {
    let phone = phone_link_summary();
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut bits = Vec::new();
    if hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\TaskFlow")
        .is_ok()
    {
        bits.push("TaskFlow=present");
    }
    if hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\CDP")
        .is_ok()
    {
        bits.push("CDP=present");
    }
    if hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\CrossDevice")
        .is_ok()
    {
        bits.push("CrossDevice=present");
    }
    format!(
        "linked_devices: {} ; {} ; note=pairing_wizard_remains_system",
        if bits.is_empty() {
            "clues=(none)".to_string()
        } else {
            bits.join(" || ")
        },
        phone
    )
}


/// Map Rudderset power plan ids to powercfg scheme aliases.
fn power_scheme_alias(id: &str) -> Option<&'static str> {
    match id.trim().to_ascii_lowercase().as_str() {
        "power_saver" | "powersaver" | "saver" | "SCHEME_MIN" => Some("SCHEME_MIN"),
        "balanced" | "SCHEME_BALANCED" => Some("SCHEME_BALANCED"),
        "high_performance" | "high" | "performance" | "SCHEME_MAX" => Some("SCHEME_MAX"),
        _ => None,
    }
}

fn power_scheme_from_output(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    if lower.contains("power saver") || lower.contains("节能") || lower.contains("scheme_min") {
        "power_saver".into()
    } else if lower.contains("high performance")
        || lower.contains("高性能")
        || lower.contains("scheme_max")
        || lower.contains("ultimate")
    {
        "high_performance".into()
    } else {
        "balanced".into()
    }
}

pub fn power_plan_summary() -> String {
    match crate::powercfg_cache::get_powercfg_snapshot() {
        Ok(snap) => {
            let line = snap.scheme_header.trim();
            let id = power_scheme_from_output(line);
            format!("power_plan: active={id} ; raw={line}")
        }
        Err(e) => format!("power_plan: unavailable ({e})"),
    }
}

pub fn power_plan_apply(plan: &str) -> Result<String, DomainError> {
    let alias = power_scheme_alias(plan).ok_or_else(|| {
        DomainError::ValidationFailed(format!(
            "未知电源计划 '{plan}'（支持: power_saver / balanced / high_performance）"
        ))
    })?;
    let status = crate::hidden_command("powercfg")
        .args(["/setactive", alias])
        .output()
        .map_err(|e| DomainError::ProviderError(format!("启动 powercfg 失败: {e}")))?;
    if !status.status.success() {
        let err = String::from_utf8_lossy(&status.stderr).trim().to_string();
        let out = String::from_utf8_lossy(&status.stdout).trim().to_string();
        let detail = if !err.is_empty() { err } else { out };
        return Err(DomainError::ProviderError(format!(
            "powercfg /setactive {alias} 失败: {detail}"
        )));
    }
    crate::powercfg_cache::invalidate_powercfg_cache();
    let after = power_plan_summary();
    let expect = power_scheme_alias(plan).unwrap();
    let got = power_scheme_from_output(&after);
    // Alias names differ from our ids; verify via mapping.
    let got_alias = power_scheme_alias(&got).unwrap_or("");
    if got_alias != expect {
        // Some OEM schemes won't map to the three aliases; still report truthfully.
        return Ok(format!(
            "ok; requested={plan}; note=active_scheme_may_be_oem; {after}"
        ));
    }
    Ok(format!("ok; {after}"))
}

#[allow(dead_code)]
fn parse_powercfg_ac_minutes(output: &str) -> Option<u32> {
    // Look for AC power setting index lines like "0x0000000a" after Current AC Power Setting Index
    let mut saw_ac = false;
    for line in output.lines() {
        let l = line.trim();
        let lower = l.to_ascii_lowercase();
        if lower.contains("current ac power setting index")
            || lower.contains("当前交流电源设置索引")
        {
            saw_ac = true;
            continue;
        }
        if saw_ac {
            if let Some(idx) = lower.find("0x") {
                let hex = &lower[idx + 2..];
                let hex = hex
                    .chars()
                    .take_while(|c| c.is_ascii_hexdigit())
                    .collect::<String>();
                if let Ok(v) = u32::from_str_radix(&hex, 16) {
                    // powercfg VIDEOIDLE/STANDBYIDLE store seconds
                    return Some(v / 60);
                }
            }
            if lower.contains("current dc") || lower.contains("电源设置索引") && !lower.contains("ac")
            {
                break;
            }
        }
    }
    None
}


#[allow(dead_code)]
fn parse_powercfg_dc_minutes(output: &str) -> Option<u32> {
    let mut saw_dc = false;
    for line in output.lines() {
        let l = line.trim();
        let lower = l.to_ascii_lowercase();
        if lower.contains("current dc power setting index")
            || lower.contains("当前直流电源设置索引")
        {
            saw_dc = true;
            continue;
        }
        if saw_dc {
            if let Some(idx) = lower.find("0x") {
                let hex = &lower[idx + 2..];
                let hex = hex
                    .chars()
                    .take_while(|c| c.is_ascii_hexdigit())
                    .collect::<String>();
                if let Ok(v) = u32::from_str_radix(&hex, 16) {
                    return Some(v / 60);
                }
            }
            if lower.contains("current ac") || lower.contains("电源设置索引") && !lower.contains("dc")
            {
                break;
            }
        }
    }
    None
}

pub fn power_timeout_summary_dc(kind: &str) -> String {
    let guid = match kind {
        "monitor" | "screen" => crate::powercfg_cache::GUID_VIDEOIDLE,
        "sleep" | "standby" => crate::powercfg_cache::GUID_STANDBYIDLE,
        "hibernate" => crate::powercfg_cache::GUID_HIBERNATEIDLE,
        "disk" | "harddisk" => crate::powercfg_cache::GUID_DISKIDLE,
        _ => return format!("power_timeout_dc: unknown_kind={kind}"),
    };
    match crate::powercfg_cache::get_powercfg_snapshot() {
        Ok(snap) => match snap.settings.get(guid).and_then(|v| v.dc) {
            Some(secs) => format!("power_timeout: kind={kind} dc_minutes={}", secs / 60),
            None => format!("power_timeout: kind={kind} dc_minutes=(unparsed)"),
        },
        Err(e) => format!("power_timeout: kind={kind} dc unavailable ({e})"),
    }
}

pub fn power_timeout_apply_dc(kind: &str, minutes: &str) -> Result<String, DomainError> {
    let mins: u32 = minutes.trim().parse().map_err(|_| {
        DomainError::ValidationFailed(format!("超时分钟数无效: '{minutes}'"))
    })?;
    let change_key = match kind {
        "monitor" | "screen" => "monitor-timeout-dc",
        "sleep" | "standby" => "standby-timeout-dc",
        "hibernate" => "hibernate-timeout-dc",
        "disk" | "harddisk" => "disk-timeout-dc",
        _ => {
            return Err(DomainError::ValidationFailed(format!(
                "未知超时类型 '{kind}'"
            )));
        }
    };
    let status = crate::hidden_command("powercfg")
        .args(["/change", change_key, &mins.to_string()])
        .output()
        .map_err(|e| DomainError::ProviderError(format!("启动 powercfg 失败: {e}")))?;
    if !status.status.success() {
        let err = String::from_utf8_lossy(&status.stderr).trim().to_string();
        return Err(DomainError::ProviderError(format!(
            "powercfg /change {change_key} 失败: {err}"
        )));
    }
    crate::powercfg_cache::invalidate_powercfg_cache();
    Ok(format!(
        "ok; set {change_key}={mins}; {}",
        power_timeout_summary_dc(kind)
    ))
}
pub fn power_timeout_summary(kind: &str) -> String {
    let guid = match kind {
        "monitor" | "screen" => crate::powercfg_cache::GUID_VIDEOIDLE,
        "sleep" | "standby" => crate::powercfg_cache::GUID_STANDBYIDLE,
        "hibernate" => crate::powercfg_cache::GUID_HIBERNATEIDLE,
        "disk" | "harddisk" => crate::powercfg_cache::GUID_DISKIDLE,
        _ => return format!("power_timeout: unknown_kind={kind}"),
    };
    match crate::powercfg_cache::get_powercfg_snapshot() {
        Ok(snap) => match snap.settings.get(guid).and_then(|v| v.ac) {
            Some(secs) => format!("power_timeout: kind={kind} ac_minutes={}", secs / 60),
            None => format!("power_timeout: kind={kind} ac_minutes=(unparsed)"),
        },
        Err(e) => format!("power_timeout: kind={kind} unavailable ({e})"),
    }
}

pub fn power_timeout_apply(kind: &str, minutes: &str) -> Result<String, DomainError> {
    let mins: u32 = minutes.trim().parse().map_err(|_| {
        DomainError::ValidationFailed(format!("超时分钟数无效: '{minutes}'"))
    })?;
    let (change_key, _) = match kind {
        "monitor" | "screen" => ("monitor-timeout-ac", "monitor"),
        "sleep" | "standby" => ("standby-timeout-ac", "sleep"),
        "hibernate" => ("hibernate-timeout-ac", "hibernate"),
        "disk" | "harddisk" => ("disk-timeout-ac", "disk"),
        _ => {
            return Err(DomainError::ValidationFailed(format!(
                "未知超时类型 '{kind}'"
            )));
        }
    };
    let status = crate::hidden_command("powercfg")
        .args(["/change", change_key, &mins.to_string()])
        .output()
        .map_err(|e| DomainError::ProviderError(format!("启动 powercfg 失败: {e}")))?;
    if !status.status.success() {
        let err = String::from_utf8_lossy(&status.stderr).trim().to_string();
        return Err(DomainError::ProviderError(format!(
            "powercfg /change {change_key} 失败: {err}"
        )));
    }
    crate::powercfg_cache::invalidate_powercfg_cache();
    Ok(format!(
        "ok; set {change_key}={mins}; {}",
        power_timeout_summary(kind)
    ))
}

fn lid_action_code(name: &str) -> Option<u32> {
    match name.trim().to_ascii_lowercase().as_str() {
        "do_nothing" | "none" | "0" => Some(0),
        "sleep" | "1" => Some(1),
        "hibernate" | "2" => Some(2),
        "shutdown" | "3" => Some(3),
        _ => None,
    }
}

fn lid_action_name(code: u32) -> &'static str {
    match code {
        0 => "do_nothing",
        1 => "sleep",
        2 => "hibernate",
        3 => "shutdown",
        _ => "unknown",
    }
}

pub fn lid_action_summary() -> String {
    match crate::powercfg_cache::get_powercfg_snapshot() {
        Ok(snap) => {
            let code = snap
                .settings
                .get(crate::powercfg_cache::GUID_LIDACTION)
                .and_then(|v| v.ac)
                .unwrap_or(1);
            format!("lid_action: ac={} ({})", lid_action_name(code), code)
        }
        Err(e) => format!("lid_action: unavailable ({e})"),
    }
}

pub fn lid_action_apply(action: &str) -> Result<String, DomainError> {
    let code = lid_action_code(action).ok_or_else(|| {
        DomainError::ValidationFailed(format!(
            "未知合盖动作 '{action}'（支持: sleep / hibernate / shutdown / do_nothing）"
        ))
    })?;
    let hex = format!("0x{code:x}");
    for (acdc, args_extra) in [("ac", "setacvalueindex"), ("dc", "setdcvalueindex")] {
        let status = crate::hidden_command("powercfg")
            .args([
                &format!("/{args_extra}"),
                "SCHEME_CURRENT",
                "SUB_BUTTONS",
                "LIDACTION",
                &hex,
            ])
            .output()
            .map_err(|e| DomainError::ProviderError(format!("启动 powercfg 失败: {e}")))?;
        if !status.status.success() {
            let err = String::from_utf8_lossy(&status.stderr).trim().to_string();
            return Err(DomainError::ProviderError(format!(
                "powercfg {args_extra} LIDACTION ({acdc}) 失败: {err}"
            )));
        }
    }
    let status = crate::hidden_command("powercfg")
        .args(["/setactive", "SCHEME_CURRENT"])
        .output()
        .map_err(|e| DomainError::ProviderError(format!("powercfg setactive 失败: {e}")))?;
    if !status.status.success() {
        let err = String::from_utf8_lossy(&status.stderr).trim().to_string();
        return Err(DomainError::ProviderError(format!(
            "应用合盖动作后 setactive 失败: {err}"
        )));
    }
    crate::powercfg_cache::invalidate_powercfg_cache();
    Ok(format!("ok; {}", lid_action_summary()))
}

pub fn button_action_read(setting_alias: &str, ac: bool) -> String {
    let guid = match setting_alias {
        "PBUTTONACTION" => crate::powercfg_cache::GUID_PBUTTONACTION,
        "SBUTTONACTION" => crate::powercfg_cache::GUID_SBUTTONACTION,
        "LIDACTION" => crate::powercfg_cache::GUID_LIDACTION,
        _ => return "sleep".to_string(),
    };
    match crate::powercfg_cache::get_powercfg_snapshot() {
        Ok(snap) => {
            let code = snap
                .settings
                .get(guid)
                .and_then(|v| if ac { v.ac } else { v.dc })
                .unwrap_or(1);
            lid_action_name(code).to_string()
        }
        Err(_) => "sleep".to_string(),
    }
}

pub fn button_action_set(setting_alias: &str, ac: bool, action: &str) -> Result<(), DomainError> {
    let code = lid_action_code(action).ok_or_else(|| {
        DomainError::ValidationFailed(format!(
            "未知电源按钮动作 '{action}'（支持: do_nothing / sleep / hibernate / shutdown）"
        ))
    })?;
    let hex = format!("0x{code:x}");
    let cmd_flag = if ac { "/setacvalueindex" } else { "/setdcvalueindex" };
    let status = crate::hidden_command("powercfg")
        .args([cmd_flag, "SCHEME_CURRENT", "SUB_BUTTONS", setting_alias, &hex])
        .output()
        .map_err(|e| DomainError::ProviderError(format!("启动 powercfg 失败: {e}")))?;
    if !status.status.success() {
        let err = String::from_utf8_lossy(&status.stderr).trim().to_string();
        return Err(DomainError::ProviderError(format!(
            "powercfg {cmd_flag} {setting_alias} 失败: {err}"
        )));
    }
    let act = crate::hidden_command("powercfg")
        .args(["/setactive", "SCHEME_CURRENT"])
        .output()
        .map_err(|e| DomainError::ProviderError(format!("powercfg setactive 失败: {e}")))?;
    if !act.status.success() {
        let err = String::from_utf8_lossy(&act.stderr).trim().to_string();
        return Err(DomainError::ProviderError(format!(
            "powercfg setactive 失败: {err}"
        )));
    }
    crate::powercfg_cache::invalidate_powercfg_cache();
    let got = button_action_read(setting_alias, ac);
    if got != action {
        return Err(DomainError::ProviderError(format!(
            "powercfg {setting_alias} (ac={ac}) 回读不匹配: want={action} got={got}"
        )));
    }
    Ok(())
}

pub fn fast_startup_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = r"SYSTEM\CurrentControlSet\Control\Session Manager\Power";
    let v = hklm
        .open_subkey(path)
        .ok()
        .and_then(|k| k.get_value::<u32, _>("HiberbootEnabled").ok());
    match v {
        Some(1) => "fast_startup: enabled=1".into(),
        Some(0) => "fast_startup: enabled=0".into(),
        Some(other) => format!("fast_startup: enabled={other}"),
        None => "fast_startup: enabled=(absent)".into(),
    }
}

pub fn fast_startup_apply(on: bool) -> Result<String, DomainError> {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = r"SYSTEM\CurrentControlSet\Control\Session Manager\Power";
    let (key, _) = hklm
        .create_subkey(path)
        .map_err(|e| DomainError::ProviderError(format!("打开快速启动注册表失败: {e}")))?;
    let v = if on { 1u32 } else { 0u32 };
    key.set_value("HiberbootEnabled", &v)
        .map_err(|e| DomainError::ProviderError(format!("写入 HiberbootEnabled 失败: {e}")))?;
    let after = key.get_value::<u32, _>("HiberbootEnabled").unwrap_or(u32::MAX);
    if after != v {
        return Err(DomainError::ProviderError(
            "已写入快速启动，但读回值不匹配（可能需要管理员权限）".into(),
        ));
    }
    Ok(format!("ok; {}", fast_startup_summary()))
}

pub fn airplane_mode_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let path = r"SYSTEM\CurrentControlSet\Control\RadioManagement\SystemRadioState";
    let reg_state = hklm
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\RadioManagement")
        .ok()
        .and_then(|k| k.get_value::<u32, _>("SystemRadioState").ok())
        .or_else(|| {
            hklm
                .open_subkey(path)
                .ok()
                .and_then(|k| k.get_value::<u32, _>("").ok())
        });
    let com = crate::windows_radio_com::get_radios_enabled().ok();
    let on = match (com, reg_state) {
        (Some(radios_on), _) => u8::from(!radios_on),
        (None, Some(1)) => 1,
        (None, Some(0)) => 0,
        (None, Some(v)) => v.min(1) as u8,
        (None, None) => {
            return "airplane: on=(unreadable) note=open_ms-settings:network-airplanemode".into();
        }
    };
    let src = if com.is_some() {
        "IRadioManager+SystemRadioState"
    } else {
        "SystemRadioState"
    };
    format!("airplane: on={on} source={src}")
}

pub fn airplane_mode_apply(on: bool) -> Result<String, DomainError> {
    crate::windows_radio_com::set_radios_enabled(!on)?;
    let radios = crate::windows_radio_com::get_radios_enabled()?;
    let airplane_now = !radios;
    if airplane_now != on {
        return Err(DomainError::ProviderError(format!(
            "飞行模式 COM 回读不匹配：want_airplane={on} radios_enabled={radios}"
        )));
    }
    Ok(format!("ok; {}", airplane_mode_summary()))
}

pub fn windows_features_summary() -> String {
    let script = r#"
$ErrorActionPreference='Stop'
try {
  $feats = Get-WindowsOptionalFeature -Online -ErrorAction Stop |
    Where-Object { $_.State -eq 'Enabled' -or $_.State -eq 'Disabled' } |
    Select-Object -First 40 FeatureName, State
  $parts = foreach ($f in $feats) { "{0}|{1}" -f $f.FeatureName, $f.State }
  if (-not $parts) { "windows_features: count=0 items=(none)" }
  else { "windows_features: count=$($parts.Count) items=$($parts -join '||')" }
} catch {
  "windows_features: error=$($_.Exception.Message)"
}
"#;
    match run_powershell(script) {
        Ok(s) => s,
        Err(e) => format!("windows_features: unavailable ({e})"),
    }
}

pub fn windows_features_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim();
    let lower = c.to_ascii_lowercase();
    if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" {
        return Ok(windows_features_summary());
    }
    if let Some(name) = c.strip_prefix("enable:") {
        let name = name.trim();
        if name.is_empty() {
            return Err(DomainError::ValidationFailed("enable: 后需要功能名".into()));
        }
        let script = format!(
            "$ErrorActionPreference='Stop'; Enable-WindowsOptionalFeature -Online -FeatureName '{name}' -NoRestart -All; 'enabled:{name}'"
        );
        let out = run_powershell(&script)?;
        return Ok(format!("ok; {out}; {}", windows_features_summary()));
    }
    if let Some(name) = c.strip_prefix("disable:") {
        let name = name.trim();
        if name.is_empty() {
            return Err(DomainError::ValidationFailed("disable: 后需要功能名".into()));
        }
        let script = format!(
            "$ErrorActionPreference='Stop'; Disable-WindowsOptionalFeature -Online -FeatureName '{name}' -NoRestart; 'disabled:{name}'"
        );
        let out = run_powershell(&script)?;
        return Ok(format!("ok; {out}; {}", windows_features_summary()));
    }
    Err(DomainError::ValidationFailed(
        "未知 Windows 功能命令（支持: refresh / enable:<名> / disable:<名>）".into(),
    ))
}

pub fn startup_impact_redirect_summary() -> String {
    "startup: open_advanced_management ; note=在左侧「高级系统管理 → 启动项」中操作 HKCU/HKLM Run".into()
}

pub fn local_account_preference_summary() -> String {
    let pref = local_account_emphasis_raw();
    let info = your_info_summary();
    format!(
        "local_account_pref: {pref} ; {info} ; note=rudderset_ui_preference_only_not_windows_account_policy"
    )
}

pub fn local_account_preference_apply(mode: &str) -> Result<String, DomainError> {
    let m = mode.trim().to_ascii_lowercase();
    if m != "local_visible" && m != "microsoft_default" {
        return Err(DomainError::ValidationFailed(
            "仅支持 local_visible / microsoft_default（Rudderset 界面偏好，不修改 Windows 账户策略）".into(),
        ));
    }
    use winreg::enums::*;
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(r"Software\Rudderset")
        .map_err(|e| DomainError::ProviderError(format!("打开 Rudderset 偏好键失败: {e}")))?;
    key.set_value("LocalAccountEmphasis", &m)
        .map_err(|e| DomainError::ProviderError(format!("写入 LocalAccountEmphasis 失败: {e}")))?;
    let readback = key
        .get_value::<String, _>("LocalAccountEmphasis")
        .map_err(|e| DomainError::ProviderError(format!("回读 LocalAccountEmphasis 失败: {e}")))?;
    if readback != m {
        return Err(DomainError::ProviderError(format!(
            "本地账户界面偏好回读不匹配：want={m} got={readback}"
        )));
    }
    Ok(format!("ok; {}", local_account_preference_summary()))
}

pub fn user_profiles_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(key) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList") else {
        return "user_profiles: (unavailable)".into();
    };
    let mut rows = Vec::new();
    for sid in key.enum_keys().filter_map(|k| k.ok()) {
        if !sid.starts_with("S-1-5-21-") {
            continue;
        }
        let Ok(sub) = key.open_subkey(&sid) else { continue };
        let path: String = sub.get_value("ProfileImagePath").unwrap_or_else(|_| "(unknown)".into());
        // Keep enough SID to distinguish accounts; full SID available in system dialog fallback.
        let short_sid = if sid.len() > 28 {
            format!("{}…{}", &sid[..12], &sid[sid.len().saturating_sub(8)..])
        } else {
            sid.clone()
        };
        rows.push(format!("{short_sid}|{path}"));
        if rows.len() >= 48 {
            break;
        }
    }
    if rows.is_empty() {
        "user_profiles: (none) ; note=open is sysdm User Profiles dialog fallback; Rudderset never deletes profiles in-app".into()
    } else {
        format!(
            "user_profiles: {} ; note=open is sysdm User Profiles dialog fallback; Rudderset never deletes profiles in-app",
            rows.join("||")
        )
    }
}

/// Commands: refresh | open
/// open launches the legacy User Profiles dialog (sysdm) as an explicitly labeled fallback.
/// Never deletes profiles in-app (destructive and not safely restorable).
pub fn user_profiles_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim().to_ascii_lowercase();
    if c.is_empty() || c == "refresh" || c == "idle" || c == "list" {
        return Ok(user_profiles_summary());
    }
    if c == "open" {
        let _ = crate::hidden_command("rundll32.exe")
            .args(["sysdm.cpl,EditUserProfiles"])
            .spawn()
            .map_err(|e| DomainError::ProviderError(format!("打开用户配置文件失败: {e}")))?;
        return Ok(format!("opened_user_profiles; {}", user_profiles_summary()));
    }
    Err(DomainError::ValidationFailed(
        "用户配置文件命令: refresh | open（open 仅为系统对话框后备；Rudderset 不在应用内删除配置文件）".into(),
    ))
}

pub fn fonts_installed_summary() -> String {
    use winreg::enums::*;
    use winreg::RegKey;

    fn collect(root: &RegKey) -> Vec<String> {
        root.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts")
            .ok()
            .map(|k| {
                k.enum_values()
                    .filter_map(|v| v.ok())
                    .map(|(name, _)| name)
                    .filter(|n| !n.trim().is_empty())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    }

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let machine = collect(&hklm);
    let user = collect(&hkcu);
    crate::format_fonts_installed_summary(&machine, &user)
}

/// Commands:
/// - refresh | list — enumerate installed font names
/// - open — shell:Fonts folder fallback only
/// - install:<path> — copy into Fonts + register (user-confirmed in UI); recorded in history
/// - confirm_uninstall:<registry display name> — remove user-installed font only after explicit confirm
/// Development/tests must never call confirm_uninstall.
pub fn fonts_installed_apply(cmd: &str) -> Result<String, DomainError> {
    let raw = cmd.trim();
    let c = raw.to_ascii_lowercase();
    if c.is_empty() || c == "refresh" || c == "idle" || c == "list" {
        return Ok(fonts_installed_summary());
    }
    if c == "open" {
        crate::hidden_command("explorer.exe")
            .arg("shell:Fonts")
            .spawn()
            .map_err(|e| DomainError::ProviderError(format!("打开 Fonts 失败: {e}")))?;
        return Ok(format!("opened_fonts_fallback; {}", fonts_installed_summary()));
    }
    if let Some(path) = raw.strip_prefix("install:") {
        return fonts_install_from_path(path.trim());
    }
    if let Some(name) = raw.strip_prefix("confirm_uninstall:") {
        return fonts_confirm_uninstall(name.trim());
    }
    if c.starts_with("uninstall:") || c.starts_with("remove:") || c.starts_with("delete:") {
        return Err(DomainError::ValidationFailed(
            "卸载字体必须使用 confirm_uninstall:<注册表显示名>，并在界面二次确认。开发过程中不要删除字体。".into(),
        ));
    }
    Err(DomainError::ValidationFailed(
        "已安装字体命令: refresh | open | install:<path> | confirm_uninstall:<name>（open 仅为 Fonts 文件夹后备）".into(),
    ))
}


fn fonts_install_from_path(path: &str) -> Result<String, DomainError> {
    let p = path.trim().trim_matches('"');
    if p.is_empty() {
        return Err(DomainError::ValidationFailed("安装字体路径不能为空".into()));
    }
    if p.chars().any(|ch| matches!(ch, '<' | '>' | '|' | '\n' | '\r' | '\0')) {
        return Err(DomainError::ValidationFailed("字体路径含非法字符".into()));
    }
    let lower = p.to_ascii_lowercase();
    if !(lower.ends_with(".ttf")
        || lower.ends_with(".otf")
        || lower.ends_with(".ttc")
        || lower.ends_with(".fon"))
    {
        return Err(DomainError::ValidationFailed(
            "仅支持 .ttf/.otf/.ttc/.fon 字体文件".into(),
        ));
    }
    let path_ps = p.replace('\'', "''");

    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
$src = '{path_ps}'
if (-not (Test-Path -LiteralPath $src)) {{ throw "font file not found: $src" }}
$fontsDir = Join-Path $env:WINDIR 'Fonts'
$name = [System.IO.Path]::GetFileName($src)
$dest = Join-Path $fontsDir $name
Copy-Item -LiteralPath $src -Destination $dest -Force
$sig = Add-Type -MemberDefinition @"
[DllImport("gdi32.dll", CharSet=CharSet.Unicode)]
public static extern int AddFontResourceW(string lpFileName);
[DllImport("user32.dll")]
public static extern int SendMessageTimeoutW(IntPtr hWnd, uint Msg, UIntPtr wParam, IntPtr lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);
"@ -Name FontInstallApi -Namespace Rudderset -PassThru -ErrorAction SilentlyContinue
if ($sig) {{
  [void][Rudderset.FontInstallApi]::AddFontResourceW($dest)
  $hwndBroadcast = [IntPtr]0xffff
  $result = [UIntPtr]::Zero
  [void][Rudderset.FontInstallApi]::SendMessageTimeoutW($hwndBroadcast, 0x001D, [UIntPtr]::Zero, [IntPtr]::Zero, 2, 1000, [ref]$result)
}}
$display = [System.IO.Path]::GetFileNameWithoutExtension($name) + ' (TrueType)'
$regPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts'
New-ItemProperty -Path $regPath -Name $display -Value $name -PropertyType String -Force | Out-Null
"ok; installed=$display; file=$name"
"#
    );
    let out = run_powershell(&script)?;
    if !out.to_ascii_lowercase().contains("ok") {
        return Err(DomainError::ProviderError(format!("安装字体未确认: {out}")));
    }
    Ok(format!("{out} ; {}", fonts_installed_summary()))
}


fn fonts_confirm_uninstall(display_name: &str) -> Result<String, DomainError> {
    let name = display_name.trim();
    if name.is_empty() {
        return Err(DomainError::ValidationFailed("卸载字体名称不能为空".into()));
    }
    if name.chars().any(|ch| matches!(ch, '<' | '>' | '|' | '\n' | '\r' | '\0')) {
        return Err(DomainError::ValidationFailed("字体名称含非法字符".into()));
    }
    let lower = name.to_ascii_lowercase();
    for blocked in [
        "segoe ui",
        "segoe ui variable",
        "consolas",
        "courier new",
        "times new roman",
        "arial",
        "microsoft yahei",
        "microsoft jhenghei",
        "simsun",
        "nirmala ui",
        "malgun gothic",
        "yu gothic",
        "microsoft sans serif",
        "tahoma",
        "verdana",
        "georgia",
        "comic sans",
        "impact",
        "lucida",
        "palatino",
        "symbol",
        "wingdings",
        "webdings",
        "marlett",
        "holo lens",
    ] {
        if lower.contains(blocked) {
            return Err(DomainError::OperationNotPermitted(
                "personalization.fonts_installed".into(),
                format!("拒绝卸载疑似系统字体「{name}」。请只卸载用户自行安装的字体。"),
            ));
        }
    }
    let name_ps = name.replace('\'', "''");
    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
$display = '{name_ps}'
$regPath = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts'
$userPath = 'HKCU:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts'
$file = $null
$hive = $null
foreach ($rp in @($userPath, $regPath)) {{
  if (-not (Test-Path $rp)) {{ continue }}
  $val = (Get-ItemProperty -Path $rp -Name $display -ErrorAction SilentlyContinue).$display
  if ($val) {{ $file = [string]$val; $hive = $rp; break }}
}}
if (-not $file) {{ throw "font registry name not found: $display" }}
$fontsDir = Join-Path $env:WINDIR 'Fonts'
$full = if ([System.IO.Path]::IsPathRooted($file)) {{ $file }} else {{ Join-Path $fontsDir $file }}
$sig = Add-Type -MemberDefinition @"
[DllImport("gdi32.dll", CharSet=CharSet.Unicode)]
public static extern int RemoveFontResourceW(string lpFileName);
[DllImport("user32.dll")]
public static extern int SendMessageTimeoutW(IntPtr hWnd, uint Msg, UIntPtr wParam, IntPtr lParam, uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);
"@ -Name FontRemoveApi -Namespace RuddersetRemove -PassThru -ErrorAction SilentlyContinue
if ($sig -and (Test-Path -LiteralPath $full)) {{
  [void][RuddersetRemove.FontRemoveApi]::RemoveFontResourceW($full)
  $hwndBroadcast = [IntPtr]0xffff
  $result = [UIntPtr]::Zero
  [void][RuddersetRemove.FontRemoveApi]::SendMessageTimeoutW($hwndBroadcast, 0x001D, [UIntPtr]::Zero, [IntPtr]::Zero, 2, 1000, [ref]$result)
}}
Remove-ItemProperty -Path $hive -Name $display -Force -ErrorAction Stop
if ((Test-Path -LiteralPath $full) -and ($full -like (Join-Path $fontsDir '*'))) {{
  Remove-Item -LiteralPath $full -Force -ErrorAction Stop
}}
"ok; uninstalled=$display; file=$file"
"#
    );
    let out = run_powershell(&script)?;
    if !out.to_ascii_lowercase().contains("ok") {
        return Err(DomainError::ProviderError(format!("卸载字体未确认: {out}")));
    }
    Ok(format!("{out} ; {}", fonts_installed_summary()))
}



#[cfg(test)]
mod windows_update_summary_tests {
    use super::{format_windows_update_summary, WindowsUpdateCache, WindowsUpdateItem};

    #[test]
    fn formats_idle_and_available() {
        let idle = WindowsUpdateCache::default();
        let s = format_windows_update_summary(&idle);
        assert!(s.contains("state=idle"));
        assert!(s.contains("count=0"));
        assert!(s.contains("items=(none)"));

        let avail = WindowsUpdateCache {
            state: "updates_available".into(),
            last_check: "2026-12-28T14:00:00Z".into(),
            items: vec![WindowsUpdateItem {
                id: "abc".into(),
                title: "Demo Update".into(),
                size_kb: 1024,
            }],
            note: "wua_com_all_pending".into(),
        };
        let s2 = format_windows_update_summary(&avail);
        assert!(s2.contains("state=updates_available"));
        assert!(s2.contains("count=1"));
        assert!(s2.contains("Demo Update|abc|1024"));
    }

    #[test]
    fn sandbox_check_populates_cache() {
        let summary = super::windows_update_apply("check").expect("check");
        assert!(summary.contains("windows_update:"));
        assert!(
            summary.contains("state=updates_available") || summary.contains("state=up_to_date"),
            "unexpected: {summary}"
        );
        let refresh = super::windows_update_apply("refresh").expect("refresh");
        assert!(refresh.contains("windows_update:"));
    }
}

#[cfg(test)]
mod power_helper_tests {
    use super::{lid_action_code, lid_action_name, power_scheme_alias, power_scheme_from_output, parse_powercfg_ac_minutes, parse_powercfg_dc_minutes};

    #[test]
    fn scheme_aliases_roundtrip() {
        assert_eq!(power_scheme_alias("balanced"), Some("SCHEME_BALANCED"));
        assert_eq!(power_scheme_alias("power_saver"), Some("SCHEME_MIN"));
        assert_eq!(power_scheme_alias("high_performance"), Some("SCHEME_MAX"));
        assert!(power_scheme_alias("nope").is_none());
    }

    #[test]
    fn scheme_from_powercfg_text() {
        assert_eq!(
            power_scheme_from_output("Power Scheme GUID: ... (Balanced)"),
            "balanced"
        );
        assert_eq!(
            power_scheme_from_output("Power Scheme GUID: ... (High performance)"),
            "high_performance"
        );
        assert_eq!(
            power_scheme_from_output("Power Scheme GUID: ... (Power saver)"),
            "power_saver"
        );
    }

    #[test]
    fn lid_codes() {
        assert_eq!(lid_action_code("do_nothing"), Some(0));
        assert_eq!(lid_action_code("sleep"), Some(1));
        assert_eq!(lid_action_name(3), "shutdown");
    }

    #[test]
    fn parse_ac_minutes_from_query() {
        let sample = r#"
Subgroup GUID: ... (Display)
Power Setting GUID: ... (Turn off display after)
    Current AC Power Setting Index: 0x00000258
    Current DC Power Setting Index: 0x0000012c
"#;
        // 0x258 = 600 seconds = 10 minutes
        assert_eq!(parse_powercfg_ac_minutes(sample), Some(10));
        // 0x12c = 300 seconds = 5 minutes
        assert_eq!(parse_powercfg_dc_minutes(sample), Some(5));
    }
}
