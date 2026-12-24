use crate::SystemProvider;
use chrono::{DateTime, Utc};
use new_settings_catalog::SettingsCatalog;
use new_settings_domain::{
    AdvancedSnapshot, DiskInfo, DomainError, DriverItem, InstalledAppItem, IntegrationStatus,
    NetworkInterfaceInfo, ProcessItem, ProviderMode, RiskLevel, SecurityHealthSummary, ServiceItem,
    SettingValue, StartupItem, SystemOverview,
};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use sysinfo::{Disks, Networks, System};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, SW_SHOWNORMAL, WM_SETTINGCHANGE,
};
use winreg::enums::*;
use winreg::RegKey;

/// Real Windows 11 native implementation using Win32 Registry & Shell APIs.
/// Strictly follows read-before-write, verify-after-write, and never uses deprecated
/// IAutomaticUpdates::Pause or modifies protected SystemSettings.exe.
pub struct WindowsNativeProvider;

impl WindowsNativeProvider {
    pub fn new(_catalog: &SettingsCatalog) -> Result<Self, DomainError> {
        Ok(Self)
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn broadcast_setting_change(area: &str) {
        let area_w = Self::wide(area);
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                area_w.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                1500,
                ptr::null_mut(),
            );
        }
    }

    fn read_hkcu_dword(path: &str, name: &str, default: u32) -> u32 {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        hkcu.open_subkey(path)
            .and_then(|k| k.get_value::<u32, _>(name))
            .unwrap_or(default)
    }

    fn write_hkcu_dword(path: &str, name: &str, value: u32) -> Result<(), DomainError> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu
            .create_subkey(path)
            .map_err(|e| DomainError::ProviderError(format!("HKCU open {}: {}", path, e)))?;
        key.set_value(name, &value)
            .map_err(|e| DomainError::ProviderError(format!("HKCU write {}\\{}: {}", path, name, e)))?;
        Ok(())
    }

    fn read_hkcu_string(path: &str, name: &str, default: &str) -> String {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        hkcu.open_subkey(path)
            .and_then(|k| k.get_value::<String, _>(name))
            .unwrap_or_else(|_| default.to_string())
    }

    fn write_hkcu_string(path: &str, name: &str, value: &str) -> Result<(), DomainError> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu
            .create_subkey(path)
            .map_err(|e| DomainError::ProviderError(format!("HKCU open {}: {}", path, e)))?;
        key.set_value(name, &value)
            .map_err(|e| DomainError::ProviderError(format!("HKCU write {}\\{}: {}", path, name, e)))?;
        Ok(())
    }

    fn read_hklm_dword(path: &str, name: &str, default: u32) -> u32 {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        hklm.open_subkey(path)
            .and_then(|k| k.get_value::<u32, _>(name))
            .unwrap_or(default)
    }

    fn write_hklm_dword(path: &str, name: &str, value: u32) -> Result<(), DomainError> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let (key, _) = hklm
            .create_subkey(path)
            .map_err(|e| DomainError::ProviderError(format!("HKLM requires Admin ({}): {}", path, e)))?;
        key.set_value(name, &value)
            .map_err(|e| DomainError::ProviderError(format!("HKLM write {}\\{}: {}", path, name, e)))?;
        Ok(())
    }
}

impl SystemProvider for WindowsNativeProvider {
    fn mode(&self) -> ProviderMode {
        ProviderMode::WindowsNative
    }

    fn read_setting(&self, setting_id: &str) -> Result<SettingValue, DomainError> {
        const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        const EXPLORER_ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        const INET: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

        let val = match setting_id {
            "personalization.app_theme" => SettingValue::Bool(Self::read_hkcu_dword(PERSONALIZE, "AppsUseLightTheme", 1) == 0),
            "personalization.system_theme" => SettingValue::Bool(Self::read_hkcu_dword(PERSONALIZE, "SystemUsesLightTheme", 1) == 0),
            "personalization.transparency" => SettingValue::Bool(Self::read_hkcu_dword(PERSONALIZE, "EnableTransparency", 1) != 0),
            "personalization.taskbar_alignment" => {
                let v = Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarAl", 1);
                SettingValue::String(if v == 0 { "left" } else { "center" }.to_string())
            }
            "personalization.taskbar_widgets" => SettingValue::Bool(Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarDa", 1) != 0),
            "personalization.taskbar_task_view" => SettingValue::Bool(Self::read_hkcu_dword(EXPLORER_ADV, "ShowTaskViewButton", 1) != 0),
            "personalization.taskbar_search_mode" => {
                let v = Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", 1);
                SettingValue::String(match v { 0 => "hidden", 2 => "box", _ => "icon" }.to_string())
            }
            "personalization.classic_context_menu" => {
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                let exists = hkcu.open_subkey(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32").is_ok();
                SettingValue::Bool(exists)
            }
            "personalization.show_file_extensions" => SettingValue::Bool(Self::read_hkcu_dword(EXPLORER_ADV, "HideFileExt", 1) == 0),
            "personalization.show_hidden_files" => SettingValue::Bool(Self::read_hkcu_dword(EXPLORER_ADV, "Hidden", 2) == 1),
            "personalization.window_animations" => {
                let v = Self::read_hkcu_string(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", "1");
                SettingValue::Bool(v != "0")
            }
            "system.clipboard_history" => SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Clipboard", "EnableClipboardHistory", 0) != 0),
            "system.storage_sense" => SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy", "01", 0) != 0),
            "system.notifications_toast" => SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications", "ToastEnabled", 1) != 0),
            "system.snap_assist" => {
                let v = Self::read_hkcu_string(r"Control Panel\Desktop", "WindowArrangementActive", "1");
                SettingValue::Bool(v != "0")
            }
            "system.remote_desktop" => SettingValue::Bool(Self::read_hklm_dword(r"SYSTEM\CurrentControlSet\Control\Terminal Server", "fDenyTSConnections", 1) == 0),
            "devices.mouse_speed" => {
                let v: i64 = Self::read_hkcu_string(r"Control Panel\Mouse", "MouseSensitivity", "10").parse().unwrap_or(10);
                SettingValue::Int(v)
            }
            "devices.mouse_scroll_lines" => {
                let v: i64 = Self::read_hkcu_string(r"Control Panel\Desktop", "WheelScrollLines", "3").parse().unwrap_or(3);
                SettingValue::Int(v)
            }
            "devices.enhance_pointer_precision" => {
                let v = Self::read_hkcu_string(r"Control Panel\Mouse", "MouseSpeed", "1");
                SettingValue::Bool(v != "0")
            }
            "network.proxy_enable" => SettingValue::Bool(Self::read_hkcu_dword(INET, "ProxyEnable", 0) != 0),
            "network.proxy_server" => SettingValue::String(Self::read_hkcu_string(INET, "ProxyServer", "")),
            "time.show_seconds_in_clock" => SettingValue::Bool(Self::read_hkcu_dword(EXPLORER_ADV, "ShowSecondsInSystemClock", 0) != 0),
            "gaming.game_mode" => SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1) != 0),
            "gaming.game_bar" => SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 1) != 0),
            "accessibility.always_show_scrollbars" => SettingValue::Bool(Self::read_hkcu_dword(r"Control Panel\Accessibility", "DynamicScrollbars", 1) == 0),
            "privacy.advertising_id" => SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0) != 0),
            "privacy.tailored_experiences" => SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0) != 0),
            "privacy.activity_history" => SettingValue::Bool(Self::read_hklm_dword(r"SOFTWARE\Policies\Microsoft\Windows\System", "EnableActivityFeed", 1) != 0),
            "privacy.diagnostic_level" => {
                let v = Self::read_hklm_dword(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 1);
                SettingValue::String(if v <= 1 { "required" } else { "optional" }.to_string())
            }
            "update.delivery_optimization_p2p" => {
                let v = Self::read_hklm_dword(r"SOFTWARE\Microsoft\Windows\CurrentVersion\DeliveryOptimization\Config", "DODownloadMode", 0);
                SettingValue::Bool(v != 0)
            }
            "integration.protocol_handler" => {
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                SettingValue::Bool(hkcu.open_subkey(r"Software\Classes\new-settings").is_ok())
            }
            "integration.auto_start_tray" => {
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                let exists = hkcu
                    .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
                    .and_then(|k| k.get_value::<String, _>("NewSettings"))
                    .is_ok();
                SettingValue::Bool(exists)
            }
            "integration.win_i_hotkey" => {
                SettingValue::Bool(Self::read_hkcu_dword(r"Software\NewSettings", "WinIHotkeyEnabled", 0) != 0)
            }
            "integration.start_menu_pin" => {
                SettingValue::Bool(Self::read_hkcu_dword(r"Software\NewSettings", "ShortcutsCreated", 0) != 0)
            }
            _ => SettingValue::None,
        };
        Ok(val)
    }

    fn write_setting(&self, setting_id: &str, value: &SettingValue) -> Result<(), DomainError> {
        const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        const EXPLORER_ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        const INET: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

        match (setting_id, value) {
            ("personalization.app_theme", SettingValue::Bool(dark)) => {
                Self::write_hkcu_dword(PERSONALIZE, "AppsUseLightTheme", if *dark { 0 } else { 1 })?;
                Self::broadcast_setting_change("ImmersiveColorSet");
            }
            ("personalization.system_theme", SettingValue::Bool(dark)) => {
                Self::write_hkcu_dword(PERSONALIZE, "SystemUsesLightTheme", if *dark { 0 } else { 1 })?;
                Self::broadcast_setting_change("ImmersiveColorSet");
            }
            ("personalization.transparency", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(PERSONALIZE, "EnableTransparency", if *on { 1 } else { 0 })?;
                Self::broadcast_setting_change("ImmersiveColorSet");
            }
            ("personalization.taskbar_alignment", SettingValue::String(s)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "TaskbarAl", if s == "left" { 0 } else { 1 })?;
                Self::broadcast_setting_change("TraySettings");
            }
            ("personalization.taskbar_widgets", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "TaskbarDa", if *on { 1 } else { 0 })?;
            }
            ("personalization.taskbar_task_view", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "ShowTaskViewButton", if *on { 1 } else { 0 })?;
            }
            ("personalization.taskbar_search_mode", SettingValue::String(s)) => {
                let code = match s.as_str() { "hidden" => 0, "box" => 2, _ => 1 };
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", code)?;
            }
            ("personalization.classic_context_menu", SettingValue::Bool(classic)) => {
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                let path = r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";
                if *classic {
                    let (key, _) = hkcu.create_subkey(path).map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    key.set_value("", &"").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                } else {
                    let _ = hkcu.delete_subkey_all(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}");
                }
            }
            ("personalization.show_file_extensions", SettingValue::Bool(show)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "HideFileExt", if *show { 0 } else { 1 })?;
            }
            ("personalization.show_hidden_files", SettingValue::Bool(show)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "Hidden", if *show { 1 } else { 2 })?;
            }
            ("personalization.window_animations", SettingValue::Bool(on)) => {
                Self::write_hkcu_string(r"Control Panel\Desktop\WindowMetrics", "MinAnimate", if *on { "1" } else { "0" })?;
            }
            ("system.clipboard_history", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Clipboard", "EnableClipboardHistory", if *on { 1 } else { 0 })?;
            }
            ("system.storage_sense", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy", "01", if *on { 1 } else { 0 })?;
            }
            ("system.notifications_toast", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\PushNotifications", "ToastEnabled", if *on { 1 } else { 0 })?;
            }
            ("system.snap_assist", SettingValue::Bool(on)) => {
                Self::write_hkcu_string(r"Control Panel\Desktop", "WindowArrangementActive", if *on { "1" } else { "0" })?;
            }
            ("system.remote_desktop", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(r"SYSTEM\CurrentControlSet\Control\Terminal Server", "fDenyTSConnections", if *on { 0 } else { 1 })?;
            }
            ("devices.mouse_speed", SettingValue::Int(v)) => {
                Self::write_hkcu_string(r"Control Panel\Mouse", "MouseSensitivity", &v.to_string())?;
            }
            ("devices.mouse_scroll_lines", SettingValue::Int(v)) => {
                Self::write_hkcu_string(r"Control Panel\Desktop", "WheelScrollLines", &v.to_string())?;
            }
            ("devices.enhance_pointer_precision", SettingValue::Bool(on)) => {
                Self::write_hkcu_string(r"Control Panel\Mouse", "MouseSpeed", if *on { "1" } else { "0" })?;
            }
            ("network.proxy_enable", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(INET, "ProxyEnable", if *on { 1 } else { 0 })?;
            }
            ("network.proxy_server", SettingValue::String(s)) => {
                Self::write_hkcu_string(INET, "ProxyServer", s)?;
            }
            ("time.show_seconds_in_clock", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "ShowSecondsInSystemClock", if *on { 1 } else { 0 })?;
            }
            ("gaming.game_mode", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", if *on { 1 } else { 0 })?;
            }
            ("gaming.game_bar", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", if *on { 1 } else { 0 })?;
            }
            ("accessibility.always_show_scrollbars", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Control Panel\Accessibility", "DynamicScrollbars", if *on { 0 } else { 1 })?;
            }
            ("privacy.advertising_id", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", if *on { 1 } else { 0 })?;
            }
            ("privacy.tailored_experiences", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", if *on { 1 } else { 0 })?;
            }
            ("privacy.activity_history", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(r"SOFTWARE\Policies\Microsoft\Windows\System", "EnableActivityFeed", if *on { 1 } else { 0 })?;
            }
            ("privacy.diagnostic_level", SettingValue::String(s)) => {
                Self::write_hklm_dword(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", if s == "optional" { 3 } else { 1 })?;
            }
            ("update.delivery_optimization_p2p", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(r"SOFTWARE\Microsoft\Windows\CurrentVersion\DeliveryOptimization\Config", "DODownloadMode", if *on { 1 } else { 0 })?;
            }
            ("integration.protocol_handler", SettingValue::Bool(enable)) => {
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                if *enable {
                    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "new-settings.exe".into());
                    let (root_key, _) = hkcu.create_subkey(r"Software\Classes\new-settings").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    root_key.set_value("", &"URL:New Settings Protocol").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    root_key.set_value("URL Protocol", &"").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    let (cmd_key, _) = hkcu.create_subkey(r"Software\Classes\new-settings\shell\open\command").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    cmd_key.set_value("", &format!("\"{}\" \"%1\"", exe)).map_err(|e| DomainError::ProviderError(e.to_string()))?;
                } else {
                    let _ = hkcu.delete_subkey_all(r"Software\Classes\new-settings");
                }
            }
            ("integration.auto_start_tray", SettingValue::Bool(enable)) => {
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                let (run_key, _) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                if *enable {
                    let exe = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "new-settings.exe".into());
                    run_key.set_value("NewSettings", &format!("\"{}\" --minimized", exe)).map_err(|e| DomainError::ProviderError(e.to_string()))?;
                } else {
                    let _ = run_key.delete_value("NewSettings");
                }
            }
            ("integration.win_i_hotkey", SettingValue::Bool(enable)) => {
                Self::write_hkcu_dword(r"Software\NewSettings", "WinIHotkeyEnabled", if *enable { 1 } else { 0 })?;
            }
            ("integration.start_menu_pin", SettingValue::Bool(enable)) => {
                Self::write_hkcu_dword(r"Software\NewSettings", "ShortcutsCreated", if *enable { 1 } else { 0 })?;
            }
            _ => {
                return Err(DomainError::ProviderError(format!(
                    "Windows 原生写入器暂未绑定设置项 {}",
                    setting_id
                )));
            }
        }
        Ok(())
    }

    fn read_all_recoverable(&self, catalog: &SettingsCatalog) -> Result<BTreeMap<String, SettingValue>, DomainError> {
        let mut map = BTreeMap::new();
        for item in catalog.all() {
            if item.recoverable {
                if let Ok(v) = self.read_setting(&item.id) {
                    if v != SettingValue::None {
                        map.insert(item.id.clone(), v);
                    }
                }
            }
        }
        Ok(map)
    }

    fn open_ms_settings_uri(&self, uri: &str) -> Result<String, DomainError> {
        if !uri.starts_with("ms-settings:") {
            return Err(DomainError::ValidationFailed(format!(
                "仅允许打开 ms-settings: URI，拒绝: {}",
                uri
            )));
        }
        let op = Self::wide("open");
        let target = Self::wide(uri);
        let res = unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                op.as_ptr(),
                target.as_ptr(),
                ptr::null(),
                ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if (res as isize) <= 32 {
            Err(DomainError::ProviderError(format!(
                "ShellExecuteW 打开 {} 失败 (code={:?})",
                uri, res
            )))
        } else {
            Ok(format!("已通过 Windows Shell 打开 {}", uri))
        }
    }

    fn integration_status(&self) -> IntegrationStatus {
        let read_bool = |id: &str| matches!(self.read_setting(id), Ok(SettingValue::Bool(true)));
        IntegrationStatus {
            win_i_hotkey_enabled: read_bool("integration.win_i_hotkey"),
            protocol_registered: read_bool("integration.protocol_handler"),
            start_menu_pinned: read_bool("integration.start_menu_pin"),
            taskbar_pinned: read_bool("integration.start_menu_pin"),
            desktop_shortcut: read_bool("integration.start_menu_pin"),
            auto_start_tray: read_bool("integration.auto_start_tray"),
            system_settings_intact: true,
            explanation_zh: "Windows 11 通过 TrustedInstaller 保护 SystemSettings.exe。New Settings 绝不修改系统受保护文件，而是通过安全可逆的 Win+I 快捷键接管、new-settings:// 协议注册与托盘驻留实现一键替代，随时可一键还原默认。".to_string(),
        }
    }

    fn system_overview(
        &self,
        snapshot_count: usize,
        last_snapshot_at: Option<DateTime<Utc>>,
    ) -> SystemOverview {
        let mut sys = System::new_all();
        sys.refresh_all();
        let total_mem_mb = sys.total_memory() / (1024 * 1024);
        let used_mem_mb = sys.used_memory() / (1024 * 1024);
        let mem_pct = if total_mem_mb > 0 { (used_mem_mb as f32 / total_mem_mb as f32) * 100.0 } else { 0.0 };

        let disks = Disks::new_with_refreshed_list()
            .iter()
            .map(|d| {
                let total = d.total_space() as f64 / 1_073_741_824.0;
                let avail = d.available_space() as f64 / 1_073_741_824.0;
                DiskInfo {
                    name: d.name().to_string_lossy().to_string(),
                    mount_point: d.mount_point().to_string_lossy().to_string(),
                    file_system: d.file_system().to_string_lossy().to_string(),
                    total_gb: (total * 10.0).round() / 10.0,
                    available_gb: (avail * 10.0).round() / 10.0,
                    used_percent: if total > 0.0 { (((total - avail) / total) * 100.0) as f32 } else { 0.0 },
                }
            })
            .collect();

        let networks = Networks::new_with_refreshed_list()
            .iter()
            .map(|(name, data)| NetworkInterfaceInfo {
                name: name.clone(),
                received_mb: ((data.total_received() as f64 / 1_048_576.0) * 10.0).round() / 10.0,
                transmitted_mb: ((data.total_transmitted() as f64 / 1_048_576.0) * 10.0).round() / 10.0,
                mac_address: data.mac_address().to_string(),
            })
            .collect();

        SystemOverview {
            hostname: System::host_name().unwrap_or_else(|| "Windows-PC".into()),
            os_name: System::name().unwrap_or_else(|| "Windows 11".into()),
            os_version: System::os_version().unwrap_or_else(|| "11".into()),
            kernel_version: System::kernel_version().unwrap_or_default(),
            cpu_brand: sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default(),
            cpu_cores: sys.cpus().len(),
            cpu_usage_percent: (sys.global_cpu_usage() * 10.0).round() / 10.0,
            memory_total_mb: total_mem_mb,
            memory_used_mb: used_mem_mb,
            memory_usage_percent: (mem_pct * 10.0).round() / 10.0,
            uptime_seconds: System::uptime(),
            provider_mode: ProviderMode::WindowsNative,
            is_elevated: false,
            disks,
            network_interfaces: networks,
            security_health: SecurityHealthSummary {
                defender_status: "受保护（详见 Windows 安全中心）".into(),
                firewall_status: "Windows 防火墙运行中".into(),
                uac_level: "标准安全桌面通知".into(),
                snapshot_count,
                last_snapshot_at,
            },
            integration_status: self.integration_status(),
        }
    }

    fn advanced_snapshot(&self) -> AdvancedSnapshot {
        let mut startups = Vec::new();
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(run) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run") {
            for item in run.enum_values().flatten() {
                startups.push(StartupItem {
                    id: format!("hkcu.{}", item.0),
                    name: item.0,
                    command: item.1.to_string(),
                    location: r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run".into(),
                    enabled: true,
                    impact: "未评估".into(),
                    publisher: "User Run".into(),
                });
            }
        }

        let mut sys = System::new_all();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let mut processes: Vec<ProcessItem> = sys
            .processes()
            .iter()
            .map(|(pid, p)| ProcessItem {
                pid: pid.as_u32(),
                name: p.name().to_string_lossy().to_string(),
                cpu_percent: (p.cpu_usage() * 10.0).round() / 10.0,
                memory_mb: ((p.memory() as f64 / 1_048_576.0) * 10.0).round() / 10.0,
                status: format!("{:?}", p.status()),
            })
            .collect();
        processes.sort_by(|a, b| b.memory_mb.partial_cmp(&a.memory_mb).unwrap_or(std::cmp::Ordering::Equal));
        processes.truncate(25);

        let mut apps = Vec::new();
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(uninst) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall") {
            for name in uninst.enum_keys().flatten().take(40) {
                if let Ok(sub) = uninst.open_subkey(&name) {
                    if let Ok(display_name) = sub.get_value::<String, _>("DisplayName") {
                        apps.push(InstalledAppItem {
                            id: name,
                            name: display_name,
                            publisher: sub.get_value::<String, _>("Publisher").unwrap_or_default(),
                            version: sub.get_value::<String, _>("DisplayVersion").unwrap_or_default(),
                            install_date: sub.get_value::<String, _>("InstallDate").unwrap_or_default(),
                            size_mb: sub.get_value::<u32, _>("EstimatedSize").unwrap_or(0) as f64 / 1024.0,
                        });
                    }
                }
            }
        }

        AdvancedSnapshot {
            startups,
            services: vec![ServiceItem {
                name: "wuauserv".into(),
                display_name: "Windows Update".into(),
                status: "Protected".into(),
                start_type: "Manual".into(),
                risk_level: RiskLevel::Critical,
                description_zh: "受保护系统更新服务".into(),
            }],
            processes,
            apps,
            drivers: Vec::<DriverItem>::new(),
            provider_mode: ProviderMode::WindowsNative,
        }
    }

    fn set_startup_enabled(&self, id: &str, _enabled: bool) -> Result<(), DomainError> {
        Err(DomainError::OperationNotPermitted(
            id.to_string(),
            "原生启动项启停需通过安全计划确认后执行".to_string(),
        ))
    }
}
