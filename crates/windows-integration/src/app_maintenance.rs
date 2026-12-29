//! Rudderset self-maintenance: uninstall cleanup, launch-path self-heal and
//! staged self-update.
//!
//! Everything here only touches locations that Rudderset itself creates:
//! HKCU\Software\Rudderset, HKCU\Software\NewSettings, the rudderset:// protocol
//! key, the Run value "NewSettings", Rudderset shortcuts, and the Tauri/WebView2
//! data folders for identifier dev.gxyt.rudderset. The one machine-wide exception
//! is the Windows Update "permanent pause" overlay, which is restored only when
//! the Rudderset ownership marker is present.
//!
//! SystemSettings.exe and the user's own Windows settings are never modified.

use std::path::{Path, PathBuf};

pub const APP_IDENTIFIER: &str = "dev.gxyt.rudderset";
pub const UNINSTALL_CLEANUP_ARG: &str = "--uninstall-cleanup";
pub const UNINSTALL_CLEANUP_ELEVATED_ARG: &str = "--uninstall-cleanup-elevated";
pub const RELEASE_DOWNLOAD_PREFIX: &str = "https://github.com/GXYTNL/Rudderset/releases/download/";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaintenanceMode {
    None,
    /// Full cleanup, run by Uninstall.exe as the current user.
    UninstallCleanup,
    /// Only the HKLM Windows Update overlay restore, run elevated on request.
    UninstallCleanupElevated,
}

pub fn maintenance_mode<I, S>(args: I) -> MaintenanceMode
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut mode = MaintenanceMode::None;
    for arg in args {
        let a = arg.as_ref().trim();
        if a.eq_ignore_ascii_case(UNINSTALL_CLEANUP_ELEVATED_ARG) {
            return MaintenanceMode::UninstallCleanupElevated;
        }
        if a.eq_ignore_ascii_case(UNINSTALL_CLEANUP_ARG) {
            mode = MaintenanceMode::UninstallCleanup;
        }
    }
    mode
}

pub fn protocol_command(exe: &str) -> String {
    format!("\"{}\" \"%1\"", exe)
}

pub fn autostart_command(exe: &str) -> String {
    format!("\"{}\" --minimized", exe)
}

/// Extract the executable path from a registry command such as
/// "C:\a b\Rudderset.exe" "%1".
pub fn exe_from_command(command: &str) -> String {
    let c = command.trim();
    if let Some(rest) = c.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return rest[..end].to_string();
        }
    }
    let lower = c.to_ascii_lowercase();
    if let Some(idx) = lower.find(".exe") {
        return c[..idx + 4].to_string();
    }
    c.to_string()
}

fn normalize_path(p: &str) -> String {
    let mut s = p.trim().trim_matches('"').replace('/', "\\").to_ascii_lowercase();
    if let Some(stripped) = s.strip_prefix("\\\\?\\") {
        s = stripped.to_string();
    }
    while s.ends_with('\\') {
        s.pop();
    }
    s
}

/// Case-insensitive Windows path comparison (quotes and \\?\ prefix ignored).
pub fn same_windows_path(a: &str, b: &str) -> bool {
    let na = normalize_path(a);
    let nb = normalize_path(b);
    !na.is_empty() && na == nb
}

pub fn command_points_to_exe(command: &str, exe: &str) -> bool {
    same_windows_path(&exe_from_command(command), exe)
}

/// Accept only Rudderset release download URLs for a Setup exe.
pub fn is_allowed_setup_url(url: &str) -> bool {
    let u = url.trim();
    if !u.starts_with(RELEASE_DOWNLOAD_PREFIX) {
        return false;
    }
    let rest = &u[RELEASE_DOWNLOAD_PREFIX.len()..];
    if rest.contains('?') || rest.contains('#') || rest.contains("..") || rest.contains('\\') {
        return false;
    }
    let parts: Vec<&str> = rest.split('/').collect();
    if parts.len() != 2 || parts[0].is_empty() {
        return false;
    }
    let name = parts[1].to_ascii_lowercase();
    name.starts_with("rudderset-setup-") && name.ends_with(".exe")
}

#[cfg(windows)]
fn safe_setup_file_name(url: &str) -> String {
    let name = url.rsplit('/').next().unwrap_or("Rudderset-Setup.exe");
    let cleaned: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        .collect();
    if cleaned.is_empty() {
        "Rudderset-Setup.exe".to_string()
    } else {
        cleaned
    }
}

/// Data / cache folders owned by Rudderset (snapshots, audit, history,
/// preferences, WebView2 profile with localStorage).
pub fn owned_data_dirs(roaming: Option<&Path>, local: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(r) = roaming {
        dirs.push(r.join(APP_IDENTIFIER));
        dirs.push(r.join("Rudderset"));
        dirs.push(r.join("NewSettings"));
    }
    if let Some(l) = local {
        dirs.push(l.join(APP_IDENTIFIER));
    }
    dirs
}

#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct CleanupReport {
    pub removed: Vec<String>,
    pub warnings: Vec<String>,
    /// True when the Rudderset-owned Windows Update overlay could not be restored
    /// (usually because administrator rights are required).
    pub overlay_needs_admin: bool,
}

fn remove_dir_if_exists(path: &Path, report: &mut CleanupReport) {
    if !path.exists() {
        return;
    }
    let mut last_err = None;
    for _ in 0..5 {
        match std::fs::remove_dir_all(path) {
            Ok(()) => {
                report.removed.push(path.display().to_string());
                return;
            }
            Err(e) => {
                last_err = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        }
    }
    if let Some(e) = last_err {
        report
            .warnings
            .push(format!("无法删除 {}: {}", path.display(), e));
    }
}

#[cfg(windows)]
fn remove_file_if_exists(path: &Path, report: &mut CleanupReport) {
    if !path.exists() {
        return;
    }
    match std::fs::remove_file(path) {
        Ok(()) => report.removed.push(path.display().to_string()),
        Err(e) => report
            .warnings
            .push(format!("无法删除 {}: {}", path.display(), e)),
    }
}

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// Shortcut files Rudderset may have created.
#[cfg(windows)]
pub fn owned_shortcut_paths() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(appdata) = env_path("APPDATA") {
        let programs = appdata.join(r"Microsoft\Windows\Start Menu\Programs");
        out.push(programs.join("Rudderset.lnk"));
        out.push(programs.join(r"Rudderset\Rudderset.lnk"));
        out.push(programs.join(r"Rudderset\卸载 Rudderset.lnk"));
        out.push(appdata.join(
            r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\Rudderset.lnk",
        ));
    }
    if let Some(profile) = env_path("USERPROFILE") {
        out.push(profile.join(r"Desktop\Rudderset.lnk"));
        out.push(profile.join(r"OneDrive\Desktop\Rudderset.lnk"));
    }
    for var in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"] {
        if let Some(od) = env_path(var) {
            out.push(od.join(r"Desktop\Rudderset.lnk"));
        }
    }
    out
}

#[cfg(windows)]
fn write_cleanup_log(report: &CleanupReport) {
    let path = std::env::temp_dir().join("rudderset-uninstall-cleanup.log");
    let mut text = String::from("Rudderset uninstall cleanup\n");
    for r in &report.removed {
        text.push_str(&format!("removed: {r}\n"));
    }
    for w in &report.warnings {
        text.push_str(&format!("warning: {w}\n"));
    }
    text.push_str(&format!(
        "overlay_needs_admin: {}\n",
        report.overlay_needs_admin
    ));
    let _ = std::fs::write(path, text);
}

#[cfg(windows)]
mod win {
    use super::*;
    use winreg::enums::*;
    use winreg::RegKey;

    const UX_PATH: &str = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
    const AU_PATH: &str = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU";

    fn delete_hkcu_tree(path: &str, report: &mut CleanupReport) {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if hkcu.open_subkey(path).is_err() {
            return;
        }
        match hkcu.delete_subkey_all(path) {
            Ok(()) => report.removed.push(format!("HKCU\\{path}")),
            Err(e) => report.warnings.push(format!("无法删除 HKCU\\{path}: {e}")),
        }
    }

    fn delete_run_value(report: &mut CleanupReport) {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let Ok(key) = hkcu.open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_ALL_ACCESS,
        ) else {
            return;
        };
        let _ = key.delete_value("Rudderset");
        if key.get_raw_value("NewSettings").is_err() && key.get_raw_value("Rudderset").is_err() {
            return;
        }
        match key.delete_value("NewSettings") {
            Ok(()) => report
                .removed
                .push(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run\NewSettings".into()),
            Err(e) => report
                .warnings
                .push(format!("无法删除开机启动项 NewSettings: {e}")),
        }
    }

    fn read_hklm_dword(path: &str, name: &str) -> Option<u32> {
        RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(path)
            .ok()
            .and_then(|k| k.get_value::<u32, _>(name).ok())
    }

    fn read_hklm_string(path: &str, name: &str) -> Option<String> {
        RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(path)
            .ok()
            .and_then(|k| k.get_value::<String, _>(name).ok())
    }

    pub fn overlay_owned() -> bool {
        read_hklm_dword(UX_PATH, "RuddersetAuNoAutoOwned").unwrap_or(0) != 0
    }

    /// Same restore rule as turning "暂停更新" off: only if Rudderset owns the
    /// overlay, put NoAutoUpdate back to its previous value (or delete it if it
    /// did not exist before), then remove the ownership markers and the
    /// indefinite pause window written together with the overlay.
    pub fn restore_owned_update_overlay(report: &mut CleanupReport) {
        if !overlay_owned() {
            return;
        }
        let prev =
            read_hklm_string(UX_PATH, "RuddersetAuNoAutoPrev").unwrap_or_else(|| "missing".to_string());
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let mut ok = true;
        if prev == "missing" {
            if let Ok(key) = hklm.open_subkey_with_flags(AU_PATH, KEY_ALL_ACCESS) {
                if key.get_raw_value("NoAutoUpdate").is_ok() {
                    if let Err(e) = key.delete_value("NoAutoUpdate") {
                        ok = false;
                        report.warnings.push(format!("无法删除 AU\\NoAutoUpdate: {e}"));
                    } else {
                        report.removed.push(format!("HKLM\\{AU_PATH}\\NoAutoUpdate"));
                    }
                }
                drop(key);
                if let Ok(k) = hklm.open_subkey(AU_PATH) {
                    let empty = k.enum_values().next().is_none() && k.enum_keys().next().is_none();
                    drop(k);
                    if empty {
                        let _ = hklm.delete_subkey(AU_PATH);
                    }
                }
            } else {
                match hklm.open_subkey(AU_PATH) {
                    // Key does not exist: nothing to restore.
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    // Readable but not writable (or other error): needs admin.
                    _ => {
                        ok = false;
                        report
                            .warnings
                            .push("无法以写入方式打开 AU 策略键（需要管理员权限）".into());
                    }
                }
            }
        } else if let Ok(v) = prev.parse::<u32>() {
            match hklm.open_subkey_with_flags(AU_PATH, KEY_ALL_ACCESS) {
                Ok(key) => {
                    if let Err(e) = key.set_value("NoAutoUpdate", &v) {
                        ok = false;
                        report.warnings.push(format!("无法恢复 AU\\NoAutoUpdate: {e}"));
                    } else {
                        report
                            .removed
                            .push(format!("HKLM\\{AU_PATH}\\NoAutoUpdate 已恢复为 {v}"));
                    }
                }
                Err(e) => {
                    ok = false;
                    report.warnings.push(format!("无法打开 AU 策略键: {e}"));
                }
            }
        }
        if ok {
            match hklm.open_subkey_with_flags(UX_PATH, KEY_ALL_ACCESS) {
                Ok(key) => {
                    for name in [
                        "RuddersetAuNoAutoOwned",
                        "RuddersetAuNoAutoPrev",
                        "PauseFeatureUpdatesEndTime",
                        "PauseQualityUpdatesEndTime",
                        "PauseUpdatesExpiryTime",
                        "PauseFeatureUpdatesStartTime",
                        "PauseQualityUpdatesStartTime",
                    ] {
                        let _ = key.delete_value(name);
                    }
                    report
                        .removed
                        .push("Rudderset 永久暂停更新覆盖（NoAutoUpdate）已恢复".into());
                }
                Err(e) => report
                    .warnings
                    .push(format!("无法清除暂停标记: {e}")),
            }
        }
        if overlay_owned() {
            report.overlay_needs_admin = true;
        }
    }

    fn run_elevated_overlay_restore() -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let script = "$p = Start-Process -FilePath $env:RUDDERSET_SELF -ArgumentList '--uninstall-cleanup-elevated' -Verb RunAs -Wait -PassThru -ErrorAction Stop; exit $p.ExitCode";
        crate::hidden_command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("RUDDERSET_SELF", &exe)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    pub fn uninstall_cleanup(allow_elevation: bool) -> CleanupReport {
        let mut report = CleanupReport::default();

        delete_hkcu_tree(r"Software\Rudderset", &mut report);
        delete_hkcu_tree(r"Software\NewSettings", &mut report);
        delete_hkcu_tree(r"Software\Classes\rudderset", &mut report);
        delete_run_value(&mut report);

        for lnk in owned_shortcut_paths() {
            remove_file_if_exists(&lnk, &mut report);
        }
        if let Some(appdata) = env_path("APPDATA") {
            let dir = appdata.join(r"Microsoft\Windows\Start Menu\Programs\Rudderset");
            let _ = std::fs::remove_dir(&dir); // only succeeds when empty
        }

        let roaming = env_path("APPDATA");
        let local = env_path("LOCALAPPDATA");
        for dir in owned_data_dirs(roaming.as_deref(), local.as_deref()) {
            remove_dir_if_exists(&dir, &mut report);
        }
        remove_dir_if_exists(&std::env::temp_dir().join("RuddersetUpdate"), &mut report);

        restore_owned_update_overlay(&mut report);
        if report.overlay_needs_admin && allow_elevation {
            let _ = run_elevated_overlay_restore();
            if !overlay_owned() {
                report.overlay_needs_admin = false;
                report
                    .removed
                    .push("Rudderset 永久暂停更新覆盖已通过管理员权限恢复".into());
            } else {
                report.warnings.push(
                    "未能恢复 Rudderset 写入的 Windows 更新永久暂停策略（需要管理员权限）".into(),
                );
            }
        }
        write_cleanup_log(&report);
        report
    }

    pub fn uninstall_cleanup_elevated() -> CleanupReport {
        let mut report = CleanupReport::default();
        restore_owned_update_overlay(&mut report);
        report
    }

    fn read_default_string(path: &str) -> Option<String> {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(path)
            .ok()
            .and_then(|k| k.get_value::<String, _>("").ok())
    }

    fn shortcut_target(lnk: &Path) -> Option<String> {
        let out = crate::hidden_command("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "(New-Object -ComObject WScript.Shell).CreateShortcut($env:RUDDERSET_LNK_PATH).TargetPath",
            ])
            .env("RUDDERSET_LNK_PATH", lnk)
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }

    fn rewrite_shortcut(lnk: &Path, exe: &Path) -> bool {
        let work_dir = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        crate::hidden_command("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut($env:RUDDERSET_LNK_PATH); $s.TargetPath = $env:RUDDERSET_EXE_PATH; $s.WorkingDirectory = $env:RUDDERSET_WORKDIR; $s.IconLocation = ($env:RUDDERSET_EXE_PATH + ',0'); $s.Save()",
            ])
            .env("RUDDERSET_LNK_PATH", lnk)
            .env("RUDDERSET_EXE_PATH", exe)
            .env("RUDDERSET_WORKDIR", &work_dir)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    /// After an upgrade or a move, point existing protocol / autostart / shortcut
    /// registrations at the executable that is actually running. Never creates a
    /// registration the user did not enable.
    pub fn heal_launch_paths() -> Vec<String> {
        let mut fixed = Vec::new();
        let Ok(exe_path) = std::env::current_exe() else {
            return fixed;
        };
        let exe = exe_path.display().to_string();
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);

        let cmd_path = r"Software\Classes\rudderset\shell\open\command";
        if hkcu.open_subkey(r"Software\Classes\rudderset").is_ok() {
            let current = read_default_string(cmd_path).unwrap_or_default();
            if !command_points_to_exe(&current, &exe) {
                if let Ok((key, _)) = hkcu.create_subkey(cmd_path) {
                    if key.set_value("", &protocol_command(&exe)).is_ok() {
                        fixed.push("rudderset:// 协议路径".to_string());
                    }
                }
            }
        }

        if let Ok(run) = hkcu.open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_ALL_ACCESS,
        ) {
            if let Ok(current) = run.get_value::<String, _>("Rudderset").or_else(|_| run.get_value::<String, _>("NewSettings")) {
                if !command_points_to_exe(&current, &exe) {
                    let _ = run.delete_value("NewSettings");
                    if run.set_value("Rudderset", &autostart_command(&exe)).is_ok() {
                        fixed.push("开机启动路径".to_string());
                    }
                }
            }
        }

        for lnk in owned_shortcut_paths() {
            if !lnk.exists() || lnk.to_string_lossy().contains("卸载") {
                continue;
            }
            let stale = match shortcut_target(&lnk) {
                Some(target) => !same_windows_path(&target, &exe),
                None => false,
            };
            if stale && rewrite_shortcut(&lnk, &exe_path) {
                fixed.push(format!("快捷方式 {}", lnk.display()));
            }
        }
        fixed
    }

    pub fn download_setup(url: &str, expected_size: Option<u64>) -> Result<PathBuf, String> {
        if !is_allowed_setup_url(url) {
            return Err("只允许下载 GXYTNL/Rudderset 发布页中的 Rudderset-Setup 安装包".into());
        }
        let dir = std::env::temp_dir().join("RuddersetUpdate");
        std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建下载目录: {e}"))?;
        let target = dir.join(safe_setup_file_name(url));
        let partial = dir.join(format!("{}.part", safe_setup_file_name(url)));
        let _ = std::fs::remove_file(&partial);
        let script = "$ProgressPreference='SilentlyContinue'; [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -Uri $env:RUDDERSET_DL_URL -OutFile $env:RUDDERSET_DL_OUT -UseBasicParsing -MaximumRedirection 10";
        let out = crate::hidden_command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("RUDDERSET_DL_URL", url)
            .env("RUDDERSET_DL_OUT", &partial)
            .output()
            .map_err(|e| format!("无法启动下载: {e}"))?;
        if !out.status.success() {
            let _ = std::fs::remove_file(&partial);
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("下载失败: {}", err.trim()));
        }
        let meta = std::fs::metadata(&partial).map_err(|e| format!("下载文件不存在: {e}"))?;
        if let Some(expected) = expected_size {
            if expected > 0 && meta.len() != expected {
                let _ = std::fs::remove_file(&partial);
                return Err(format!(
                    "安装包大小校验失败（期望 {expected} 字节，实际 {} 字节），已删除下载文件",
                    meta.len()
                ));
            }
        }
        let mut header = [0u8; 2];
        {
            use std::io::Read;
            let mut f = std::fs::File::open(&partial).map_err(|e| e.to_string())?;
            if f.read_exact(&mut header).is_err() {
                let _ = std::fs::remove_file(&partial);
                return Err("下载文件不是有效的安装程序".into());
            }
        }
        if &header != b"MZ" || meta.len() < 512 * 1024 {
            let _ = std::fs::remove_file(&partial);
            return Err("下载内容不是有效的 Windows 安装程序，已删除".into());
        }
        let _ = std::fs::remove_file(&target);
        std::fs::rename(&partial, &target).map_err(|e| format!("保存安装包失败: {e}"))?;
        Ok(target)
    }

    /// Start a hidden waiter that launches the downloaded Setup after this
    /// process exits, so the running Rudderset.exe is not locked during upgrade.
    pub fn launch_setup_after_exit(setup: &Path) -> Result<(), String> {
        let dir = std::env::temp_dir().join("RuddersetUpdate");
        let canon_dir = dir.canonicalize().map_err(|e| e.to_string())?;
        let canon = setup
            .canonicalize()
            .map_err(|e| format!("安装包不存在: {e}"))?;
        let name = setup
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !canon.starts_with(&canon_dir)
            || !name.starts_with("rudderset-setup-")
            || !name.ends_with(".exe")
        {
            return Err("安装包路径无效".into());
        }
        let pid = std::process::id();
        let script = format!(
            "try {{ Wait-Process -Id {pid} -Timeout 120 -ErrorAction SilentlyContinue }} catch {{}}; Start-Sleep -Milliseconds 800; Start-Process -FilePath $env:RUDDERSET_SETUP"
        );
        crate::hidden_command("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &script,
            ])
            .env("RUDDERSET_SETUP", setup)
            .spawn()
            .map_err(|e| format!("无法启动安装程序: {e}"))?;
        Ok(())
    }

    pub fn launch_uninstaller() -> Result<String, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let dir = exe.parent().ok_or("无法定位程序目录")?;
        let uninstaller = dir.join("Uninstall.exe");
        if !uninstaller.exists() {
            return Err("当前目录没有 Uninstall.exe（便携版没有卸载程序，请直接删除程序文件夹）".into());
        }
        std::process::Command::new(&uninstaller)
            .spawn()
            .map_err(|e| format!("无法启动卸载程序: {e}"))?;
        Ok(uninstaller.display().to_string())
    }
}

#[cfg(windows)]
pub use win::{
    download_setup, heal_launch_paths, launch_setup_after_exit, launch_uninstaller,
    uninstall_cleanup, uninstall_cleanup_elevated,
};

#[cfg(not(windows))]
pub fn heal_launch_paths() -> Vec<String> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn uninstall_cleanup(_allow_elevation: bool) -> CleanupReport {
    let mut report = CleanupReport::default();
    let roaming = env_path("APPDATA");
    let local = env_path("LOCALAPPDATA");
    for dir in owned_data_dirs(roaming.as_deref(), local.as_deref()) {
        remove_dir_if_exists(&dir, &mut report);
    }
    report
}

#[cfg(not(windows))]
pub fn uninstall_cleanup_elevated() -> CleanupReport {
    CleanupReport::default()
}

#[cfg(not(windows))]
pub fn download_setup(_url: &str, _expected_size: Option<u64>) -> Result<PathBuf, String> {
    Err("应用内下载更新仅支持 Windows".into())
}

#[cfg(not(windows))]
pub fn launch_setup_after_exit(_setup: &Path) -> Result<(), String> {
    Err("应用内安装更新仅支持 Windows".into())
}

#[cfg(not(windows))]
pub fn launch_uninstaller() -> Result<String, String> {
    Err("卸载程序仅支持 Windows".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_maintenance_modes() {
        assert_eq!(maintenance_mode(["--minimized"]), MaintenanceMode::None);
        assert_eq!(
            maintenance_mode(["--uninstall-cleanup"]),
            MaintenanceMode::UninstallCleanup
        );
        assert_eq!(
            maintenance_mode(["--UNINSTALL-CLEANUP-ELEVATED"]),
            MaintenanceMode::UninstallCleanupElevated
        );
    }

    #[test]
    fn parses_quoted_commands() {
        assert_eq!(
            exe_from_command(r#""C:\Users\a b\Rudderset.exe" "%1""#),
            r"C:\Users\a b\Rudderset.exe"
        );
        assert_eq!(
            exe_from_command(r"D:\Apps\Rudderset.exe --minimized"),
            r"D:\Apps\Rudderset.exe"
        );
        assert!(command_points_to_exe(
            r#""c:\users\x\appdata\local\rudderset\rudderset.exe" --minimized"#,
            r"C:\Users\x\AppData\Local\Rudderset\Rudderset.exe"
        ));
        assert!(!command_points_to_exe(
            r#""C:\Old\Rudderset.exe" "%1""#,
            r"C:\Users\x\AppData\Local\Rudderset\Rudderset.exe"
        ));
        assert!(same_windows_path(
            r"\\?\C:\A\Rudderset.exe",
            "C:/A/rudderset.exe"
        ));
    }

    #[test]
    fn validates_setup_urls() {
        assert!(is_allowed_setup_url(
            "https://github.com/GXYTNL/Rudderset/releases/download/v0.1.6/Rudderset-Setup-0.1.6.exe"
        ));
        assert!(!is_allowed_setup_url(
            "https://github.com/evil/Rudderset/releases/download/v0.1.6/Rudderset-Setup-0.1.6.exe"
        ));
        assert!(!is_allowed_setup_url(
            "http://github.com/GXYTNL/Rudderset/releases/download/v0.1.6/Rudderset-Setup-0.1.6.exe"
        ));
        assert!(!is_allowed_setup_url(
            "https://github.com/GXYTNL/Rudderset/releases/download/v0.1.6/Rudderset-0.1.6-portable-win-x64.zip"
        ));
        assert!(!is_allowed_setup_url(
            "https://github.com/GXYTNL/Rudderset/releases/download/../../evil/Rudderset-Setup-1.exe"
        ));
        assert!(!is_allowed_setup_url(
            "https://github.com/GXYTNL/Rudderset/releases/download/v1/Rudderset-Setup-1.exe?x=1"
        ));
    }

    #[test]
    fn owned_dirs_do_not_include_install_dir() {
        let dirs = owned_data_dirs(Some(Path::new("/r")), Some(Path::new("/l")));
        assert!(dirs.contains(&Path::new("/r").join("dev.gxyt.rudderset")));
        assert!(dirs.contains(&Path::new("/l").join("dev.gxyt.rudderset")));
        assert!(!dirs.contains(&Path::new("/l").join("Rudderset")));
    }

    #[test]
    fn builds_commands() {
        assert_eq!(protocol_command(r"C:\R.exe"), r#""C:\R.exe" "%1""#);
        assert_eq!(autostart_command(r"C:\R.exe"), r#""C:\R.exe" --minimized"#);
    }
}
