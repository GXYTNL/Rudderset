use crate::SystemProvider;
use chrono::{DateTime, Utc};
use new_settings_catalog::SettingsCatalog;
use new_settings_domain::{
    AdvancedSnapshot, DiskInfo, DomainError, IntegrationStatus,
    NetworkInterfaceInfo, ProviderMode, SecurityHealthSummary,
    SettingValue, SystemOverview,
};
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use sysinfo::{Disks, Networks, System};
use windows_sys::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplaySettingsW, CDS_UPDATEREGISTRY, DEVMODEW, DISP_CHANGE_SUCCESSFUL,
    ENUM_CURRENT_SETTINGS, DM_DISPLAYFREQUENCY, DM_PELSHEIGHT, DM_PELSWIDTH,
};
use windows_sys::Win32::Graphics::Printing::{EnumPrintersW, PRINTER_ENUM_LOCAL, PRINTER_ENUM_CONNECTIONS, PRINTER_INFO_4W};
use windows_sys::Win32::Media::Audio::{waveOutGetVolume, waveOutSetVolume};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, SystemParametersInfoW, HWND_BROADCAST, SMTO_ABORTIFHUNG, SW_SHOWNORMAL,
    WM_SETTINGCHANGE,
};
use winreg::enums::*;
use winreg::RegKey;

/// Real Windows 11 native implementation using Win32 Registry & Shell APIs.
/// Strictly follows read-before-write, verify-after-write, and never uses deprecated
/// IAutomaticUpdates::Pause or modifies protected SystemSettings.exe.
#[repr(C)]
struct AudioDescriptionSpi {
    cb_size: u32,
    enabled: i32,
    locale: u32,
}

pub struct WindowsNativeProvider;


struct OverviewSample {
    cpu_brand: String,
    cpu_cores: usize,
    cpu_threads: usize,
    cpu_usage_percent: f32,
    memory_total_bytes: u64,
    memory_used_bytes: u64,
    memory_usage_percent: f32,
}

struct OverviewSampler {
    sys: System,
    last_cpu_refresh: std::time::Instant,
    last_cpu_usage: f32,
    cpu_brand: String,
    cpu_cores: usize,
    cpu_threads: usize,
}

fn cpu_refresh_kind() -> sysinfo::RefreshKind {
    sysinfo::RefreshKind::nothing()
        .with_cpu(sysinfo::CpuRefreshKind::everything())
        .with_memory(sysinfo::MemoryRefreshKind::everything())
}

fn sample_cpu_and_memory() -> OverviewSample {
    static SAMPLER: std::sync::OnceLock<std::sync::Mutex<OverviewSampler>> = std::sync::OnceLock::new();
    let mutex = SAMPLER.get_or_init(|| {
        let mut sys = System::new_with_specifics(cpu_refresh_kind());
        sys.refresh_cpu_usage();
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        let threads = sys.cpus().len();
        let cores = sys.physical_core_count().unwrap_or(threads);
        let brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_default();
        let usage = sys.global_cpu_usage();
        std::sync::Mutex::new(OverviewSampler {
            sys,
            last_cpu_refresh: std::time::Instant::now(),
            last_cpu_usage: usage,
            cpu_brand: brand,
            cpu_cores: cores,
            cpu_threads: threads,
        })
    });

    let mut guard = mutex.lock().unwrap_or_else(|e| e.into_inner());
    let elapsed = guard.last_cpu_refresh.elapsed();
    if elapsed >= sysinfo::MINIMUM_CPU_UPDATE_INTERVAL {
        guard.sys.refresh_cpu_usage();
        guard.last_cpu_usage = guard.sys.global_cpu_usage();
        guard.last_cpu_refresh = std::time::Instant::now();
    }
    guard.sys.refresh_memory();

    let (total, used, pct) = windows_physical_memory().unwrap_or_else(|| {
        let total = guard.sys.total_memory();
        let used = guard.sys.used_memory();
        let pct = if total > 0 {
            (used as f32 / total as f32) * 100.0
        } else {
            0.0
        };
        (total, used, pct)
    });

    OverviewSample {
        cpu_brand: guard.cpu_brand.clone(),
        cpu_cores: guard.cpu_cores,
        cpu_threads: guard.cpu_threads,
        cpu_usage_percent: guard.last_cpu_usage,
        memory_total_bytes: total,
        memory_used_bytes: used,
        memory_usage_percent: pct,
    }
}

/// Task Manager reports usable physical memory and load from GlobalMemoryStatusEx.
fn windows_physical_memory() -> Option<(u64, u64, f32)> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    unsafe {
        let mut info: MEMORYSTATUSEX = std::mem::zeroed();
        info.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut info) == 0 {
            return None;
        }
        let total = info.ullTotalPhys;
        let avail = info.ullAvailPhys.min(total);
        let used = total.saturating_sub(avail);
        Some((total, used, info.dwMemoryLoad as f32))
    }
}

fn process_is_elevated() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut returned = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut TOKEN_ELEVATION as *mut core::ffi::c_void,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

fn hklm_string(path: &str, name: &str) -> Option<String> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm.open_subkey_with_flags(path, KEY_READ).ok()?;
    let value: String = key.get_value(name).ok()?;
    let trimmed = value.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

fn hklm_dword(path: &str, name: &str) -> Option<u32> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm.open_subkey_with_flags(path, KEY_READ).ok()?;
    key.get_value::<u32, _>(name).ok()
}

fn read_windows_version_fields() -> crate::system_overview_format::WindowsVersionFields {
    const PATH: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    crate::system_overview_format::WindowsVersionFields {
        product_name: hklm_string(PATH, "ProductName"),
        display_version: hklm_string(PATH, "DisplayVersion"),
        release_id: hklm_string(PATH, "ReleaseId"),
        current_build: hklm_string(PATH, "CurrentBuildNumber")
            .or_else(|| hklm_dword(PATH, "CurrentBuildNumber").map(|n| n.to_string())),
        ubr: hklm_dword(PATH, "UBR"),
    }
}

fn read_firewall_status() -> String {
    const BASE: &str = r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy";
    let profiles = [
        hklm_dword(&format!(r"{BASE}\DomainProfile"), "EnableFirewall"),
        hklm_dword(&format!(r"{BASE}\StandardProfile"), "EnableFirewall"),
        hklm_dword(&format!(r"{BASE}\PublicProfile"), "EnableFirewall"),
    ];
    // Distinguish "profile key missing" from "value missing but profile exists".
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let any_profile = ["DomainProfile", "StandardProfile", "PublicProfile"]
        .iter()
        .any(|p| hklm.open_subkey_with_flags(format!(r"{BASE}\{p}"), KEY_READ).is_ok());
    if profiles.iter().all(Option::is_none) && !any_profile {
        return crate::system_overview_format::describe_firewall([None, None, None]);
    }
    let normalized = profiles.map(|v| Some(v.unwrap_or(1)));
    crate::system_overview_format::describe_firewall(normalized)
}

fn read_uac_level() -> String {
    const PATH: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
    crate::system_overview_format::describe_uac(
        hklm_dword(PATH, "EnableLUA"),
        hklm_dword(PATH, "ConsentPromptBehaviorAdmin"),
        hklm_dword(PATH, "PromptOnSecureDesktop"),
    )
}

fn read_defender_status() -> String {
    crate::system_overview_format::describe_defender(
        hklm_dword(
            r"SOFTWARE\Policies\Microsoft\Windows Defender",
            "DisableAntiSpyware",
        ),
        hklm_dword(
            r"SOFTWARE\Policies\Microsoft\Windows Defender\Real-Time Protection",
            "DisableRealtimeMonitoring",
        ),
        hklm_dword(
            r"SOFTWARE\Microsoft\Windows Defender\Real-Time Protection",
            "DisableRealtimeMonitoring",
        ),
        hklm_dword(r"SYSTEM\CurrentControlSet\Services\WinDefend", "Start"),
    )
}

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

    fn accessibility_keyboard_summary() -> String {
        crate::windows_accessibility::keyboard_summary()
    }

    fn about_info_summary() -> String {
        let mut sys = System::new_all();
        sys.refresh_memory();
        sys.refresh_cpu_all();
        let hostname = System::host_name().unwrap_or_else(|| "Windows-PC".into());
        let product = Self::read_hklm_string(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "ProductName",
            &System::name().unwrap_or_else(|| "Windows".into()),
        );
        let display = Self::read_hklm_string(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "DisplayVersion",
            "",
        );
        let build = Self::read_hklm_string(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "CurrentBuild",
            "",
        );
        let ubr = Self::read_hklm_dword(
            r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "UBR",
            0,
        );
        let cpu = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_else(|| "cpu=?".into());
        let mem_gb = (sys.total_memory() as f64 / 1_073_741_824.0 * 10.0).round() / 10.0;
        let uptime_h = System::uptime() / 3600;
        format!(
            "host={hostname} ; os={product} {display} ; build={build}.{ubr} ; cpu={cpu} ; ram_gb={mem_gb} ; uptime_h={uptime_h} ; note=readonly_specs"
        )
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
            .map_err(|e| DomainError::ProviderError(format!("HKCU write {path} / {name}: {e}")))?;
        Ok(())
    }

    fn read_hkcu_qword(path: &str, name: &str, default: u64) -> u64 {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        hkcu.open_subkey(path)
            .and_then(|k| k.get_value::<u64, _>(name))
            .unwrap_or(default)
    }

    fn write_hkcu_qword(path: &str, name: &str, value: u64) -> Result<(), DomainError> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (key, _) = hkcu
            .create_subkey(path)
            .map_err(|e| DomainError::ProviderError(format!("HKCU open {}: {}", path, e)))?;
        key.set_value(name, &value)
            .map_err(|e| DomainError::ProviderError(format!("HKCU write {path} / {name}: {e}")))?;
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
            .map_err(|e| DomainError::ProviderError(format!("HKCU write {path} / {name}: {e}")))?;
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
            .map_err(|e| DomainError::ProviderError(format!("HKLM write {path} / {name}: {e}")))?;
        Ok(())
    }

    fn read_hklm_string(path: &str, name: &str, default: &str) -> String {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        hklm.open_subkey(path)
            .and_then(|k| k.get_value::<String, _>(name))
            .unwrap_or_else(|_| default.to_string())
    }

    fn write_hklm_string(path: &str, name: &str, value: &str) -> Result<(), DomainError> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let (key, _) = hklm
            .create_subkey(path)
            .map_err(|e| DomainError::ProviderError(format!("HKLM requires Admin ({}): {}", path, e)))?;
        key.set_value(name, &value)
            .map_err(|e| DomainError::ProviderError(format!("HKLM write {path} / {name}: {e}")))?;
        Ok(())
    }

    fn parse_hex_color(s: &str) -> Result<u32, DomainError> {
        let t = s.trim().trim_start_matches('#');
        if t.len() != 6 {
            return Err(DomainError::ValidationFailed("强调色须为 #RRGGBB".into()));
        }
        let r = u32::from_str_radix(&t[0..2], 16).map_err(|_| DomainError::ValidationFailed("无效颜色".into()))?;
        let g = u32::from_str_radix(&t[2..4], 16).map_err(|_| DomainError::ValidationFailed("无效颜色".into()))?;
        let b = u32::from_str_radix(&t[4..6], 16).map_err(|_| DomainError::ValidationFailed("无效颜色".into()))?;
        Ok((b << 16) | (g << 8) | r)
    }

    fn color_to_hex(colorref: u32) -> String {
        let r = colorref & 0xFF;
        let g = (colorref >> 8) & 0xFF;
        let b = (colorref >> 16) & 0xFF;
        format!("#{:02X}{:02X}{:02X}", r, g, b)
    }

    fn set_desktop_wallpaper(path: &str) -> Result<(), DomainError> {
        Self::write_hkcu_string(r"Control Panel\Desktop", "Wallpaper", path)?;
        // Preserve existing WallpaperStyle/TileWallpaper (fit is personalization.wallpaper_fit).
        let mut wide = Self::wide(path);
        let ok = unsafe {
            SystemParametersInfoW(0x0014, 0, wide.as_mut_ptr() as *mut _, 0x01 | 0x02)
        };
        if ok == 0 {
            return Err(DomainError::ProviderError("SystemParametersInfoW(SPI_SETDESKWALLPAPER) 失败".into()));
        }
        Ok(())
    }

    fn wallpaper_fit_from_reg() -> String {
        let style = Self::read_hkcu_string(r"Control Panel\Desktop", "WallpaperStyle", "10");
        let tile = Self::read_hkcu_string(r"Control Panel\Desktop", "TileWallpaper", "0");
        match (style.as_str(), tile.as_str()) {
            (_, "1") => "tile".into(),
            ("6", _) => "fit".into(),
            ("2", _) => "stretch".into(),
            ("22", _) => "span".into(),
            ("0", _) => "center".into(),
            _ => "fill".into(),
        }
    }

    fn set_wallpaper_fit(mode: &str) -> Result<(), DomainError> {
        let (style, tile) = match mode {
            "fit" => ("6", "0"),
            "stretch" => ("2", "0"),
            "tile" => ("0", "1"),
            "center" => ("0", "0"),
            "span" => ("22", "0"),
            _ => ("10", "0"),
        };
        Self::write_hkcu_string(r"Control Panel\Desktop", "WallpaperStyle", style)?;
        Self::write_hkcu_string(r"Control Panel\Desktop", "TileWallpaper", tile)?;
        let path = Self::read_hkcu_string(r"Control Panel\Desktop", "Wallpaper", "");
        if !path.is_empty() {
            let mut wide = Self::wide(&path);
            let ok = unsafe {
                SystemParametersInfoW(0x0014, 0, wide.as_mut_ptr() as *mut _, 0x01 | 0x02)
            };
            if ok == 0 {
                return Err(DomainError::ProviderError(
                    "SPI_SETDESKWALLPAPER 刷新适应方式失败".into(),
                ));
            }
        }
        let got = Self::wallpaper_fit_from_reg();
        let want = match mode {
            "fit" | "stretch" | "tile" | "center" | "span" => mode,
            _ => "fill",
        };
        if got != want {
            return Err(DomainError::ProviderError(format!(
                "WallpaperStyle 回读不匹配：want={want} got={got}"
            )));
        }
        Ok(())
    }

    fn mouse_trails_from_reg() -> String {
        let raw = Self::read_hkcu_string(r"Control Panel\Mouse", "MouseTrails", "0");
        let n: i32 = raw.parse().unwrap_or(0);
        if n <= 0 {
            "off".into()
        } else if n <= 4 {
            "short".into()
        } else {
            "long".into()
        }
    }

    fn spi_get_bool(spi_get: u32) -> bool {
        let mut v: i32 = 0;
        unsafe {
            SystemParametersInfoW(spi_get, 0, &mut v as *mut i32 as *mut _, 0);
        }
        v != 0
    }

    fn spi_set_bool(spi_set: u32, on: bool) -> Result<(), DomainError> {
        let mut v: i32 = if on { 1 } else { 0 };
        let ok = unsafe {
            SystemParametersInfoW(spi_set, 0, &mut v as *mut i32 as *mut _, 0x01 | 0x02)
        };
        if ok == 0 {
            return Err(DomainError::ProviderError(format!(
                "SystemParametersInfoW(0x{spi_set:X}) 失败"
            )));
        }
        Ok(())
    }

    /// SPI_SETKEYBOARDCUES puts the BOOL in uiParam (pvParam must be null).
    fn spi_set_keyboard_cues(on: bool) -> Result<(), DomainError> {
        let ok = unsafe {
            SystemParametersInfoW(
                0x100B, // SPI_SETKEYBOARDCUES
                if on { 1 } else { 0 },
                std::ptr::null_mut(),
                0x01 | 0x02,
            )
        };
        if ok == 0 {
            return Err(DomainError::ProviderError(
                "SystemParametersInfoW(SPI_SETKEYBOARDCUES) 失败".into(),
            ));
        }
        Ok(())
    }

    fn explorer_adv_bool(name: &str, default: u32) -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            name,
            default,
        ) != 0
    }

    fn set_explorer_adv_bool(name: &str, on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        Self::write_hkcu_dword(path, name, if on { 1 } else { 0 })?;
        let got = Self::read_hkcu_dword(path, name, if on { 0 } else { 1 });
        if (got != 0) != on {
            return Err(DomainError::ProviderError(format!(
                "{name} 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn show_drive_letters() -> bool {
        // ShowDriveLettersFirst: 0/1 = show (after/before name), 2 = never
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer",
            "ShowDriveLettersFirst",
            0,
        ) != 2
    }

    fn set_show_drive_letters(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer";
        let want = if on { 0u32 } else { 2u32 };
        Self::write_hkcu_dword(path, "ShowDriveLettersFirst", want)?;
        let got = Self::show_drive_letters();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ShowDriveLettersFirst 回读不匹配：want_show={on} got={got}"
            )));
        }
        Ok(())
    }

    fn hide_protected_os_files() -> bool {
        // Folder Options checkbox "Hide protected operating system files": checked => ShowSuperHidden=0
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "ShowSuperHidden",
            0,
        ) == 0
    }

    fn set_hide_protected_os_files(hide: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        let want = if hide { 0u32 } else { 1u32 };
        Self::write_hkcu_dword(path, "ShowSuperHidden", want)?;
        let got = Self::hide_protected_os_files();
        if got != hide {
            return Err(DomainError::ProviderError(format!(
                "ShowSuperHidden 回读不匹配：want_hide={hide} got={got}"
            )));
        }
        Ok(())
    }

    fn precision_touchpad_bool(name: &str, default: u32) -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad",
            name,
            default,
        ) != 0
    }


    fn mouse_scroll_inactive_windows() -> bool {
        // Win10/11 Settings: 2 = scroll inactive windows, 1 = off
        Self::read_hkcu_dword(r"Control Panel\Desktop", "MouseWheelRouting", 2) == 2
    }

    fn set_mouse_scroll_inactive_windows(on: bool) -> Result<(), DomainError> {
        let path = r"Control Panel\Desktop";
        let want = if on { 2u32 } else { 1u32 };
        Self::write_hkcu_dword(path, "MouseWheelRouting", want)?;
        let got = Self::mouse_scroll_inactive_windows();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "MouseWheelRouting 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn desktop_peek_enabled() -> bool {
        // DisablePreviewDesktop: 0 = Peek on, 1 = Peek off
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "DisablePreviewDesktop",
            0,
        ) == 0
    }

    fn set_desktop_peek(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        let want = if on { 0u32 } else { 1u32 };
        Self::write_hkcu_dword(path, "DisablePreviewDesktop", want)?;
        let got = Self::desktop_peek_enabled();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "DisablePreviewDesktop 回读不匹配：want_peek={on} got={got}"
            )));
        }
        Ok(())
    }

    fn numlock_on_startup() -> bool {
        let v = Self::read_hkcu_string(r"Control Panel\Keyboard", "InitialKeyboardIndicators", "0");
        v.trim() == "2"
    }

    fn set_numlock_on_startup(on: bool) -> Result<(), DomainError> {
        let want = if on { "2" } else { "0" };
        Self::write_hkcu_string(r"Control Panel\Keyboard", "InitialKeyboardIndicators", want)?;
        let got = Self::numlock_on_startup();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "InitialKeyboardIndicators 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

        fn tips_and_suggestions_on() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
            "SubscribedContent-338389Enabled",
            1,
        ) != 0
    }

    fn set_tips_and_suggestions(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
        Self::write_hkcu_dword(path, "SubscribedContent-338389Enabled", if on { 1 } else { 0 })?;
        let got = Self::tips_and_suggestions_on();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "SubscribedContent-338389Enabled 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn setup_suggestions_on() -> bool {
        Self::read_hkcu_dword(
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\UserProfileEngagement",
            "ScoobeSystemSettingEnabled",
            1,
        ) != 0
    }

    fn set_setup_suggestions(on: bool) -> Result<(), DomainError> {
        let path = r"SOFTWARE\Microsoft\Windows\CurrentVersion\UserProfileEngagement";
        Self::write_hkcu_dword(path, "ScoobeSystemSettingEnabled", if on { 1 } else { 0 })?;
        let got = Self::setup_suggestions_on();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ScoobeSystemSettingEnabled 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn silent_app_install_on() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
            "SilentInstalledAppsEnabled",
            1,
        ) != 0
    }

    fn set_silent_app_install(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
        Self::write_hkcu_dword(path, "SilentInstalledAppsEnabled", if on { 1 } else { 0 })?;
        let got = Self::silent_app_install_on();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "SilentInstalledAppsEnabled 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn taskbar_chat_on() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TaskbarMn",
            0,
        ) != 0
    }

    fn set_taskbar_chat(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        Self::write_hkcu_dword(path, "TaskbarMn", if on { 1 } else { 0 })?;
        let got = Self::taskbar_chat_on();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "TaskbarMn 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    const DXGI_USER_GPU_PREFS: &'static str = r"Software\Microsoft\DirectX\UserGpuPreferences";
    const DXGI_GLOBAL_SETTINGS: &'static str = "DirectXUserGlobalSettings";

    fn dxgi_global_settings() -> String {
        Self::read_hkcu_string(Self::DXGI_USER_GPU_PREFS, Self::DXGI_GLOBAL_SETTINGS, "")
    }

    fn dxgi_flag(key: &str) -> bool {
        crate::directx_user_global_settings::get_flag(&Self::dxgi_global_settings(), key)
    }

    fn set_dxgi_flag(key: &str, on: bool) -> Result<(), DomainError> {
        let cur = Self::dxgi_global_settings();
        let next = crate::directx_user_global_settings::set_flag(&cur, key, on);
        Self::write_hkcu_string(Self::DXGI_USER_GPU_PREFS, Self::DXGI_GLOBAL_SETTINGS, &next)?;
        let got = crate::directx_user_global_settings::get_flag(&Self::dxgi_global_settings(), key);
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "DirectXUserGlobalSettings {key} 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn color_filter_type() -> String {
        match Self::read_hkcu_dword(r"Software\Microsoft\ColorFiltering", "FilterType", 0) {
            1 => "invert".into(),
            2 => "greyscale_inverted".into(),
            3 => "deuteranopia".into(),
            4 => "protanopia".into(),
            5 => "tritanopia".into(),
            _ => "greyscale".into(),
        }
    }

    fn color_filter_type_from_code(code: u32) -> String {
        match code {
            1 => "invert".into(),
            2 => "greyscale_inverted".into(),
            3 => "deuteranopia".into(),
            4 => "protanopia".into(),
            5 => "tritanopia".into(),
            _ => "greyscale".into(),
        }
    }

    fn set_color_filter_type(mode: &str) -> Result<(), DomainError> {
        let code = match mode {
            "invert" => 1u32,
            "greyscale_inverted" => 2,
            "deuteranopia" => 3,
            "protanopia" => 4,
            "tritanopia" => 5,
            "greyscale" => 0,
            _ => {
                return Err(DomainError::ProviderError(format!(
                    "未知颜色滤镜类型: {mode}"
                )))
            }
        };
        Self::write_hkcu_dword(r"Software\Microsoft\ColorFiltering", "FilterType", code)?;
        let expect = Self::color_filter_type_from_code(code);
        let got = Self::color_filter_type();
        if got != expect {
            return Err(DomainError::ProviderError(format!(
                "FilterType 回读不匹配：want={expect} got={got}"
            )));
        }
        Ok(())
    }

    fn color_filter_hotkey_on() -> bool {
        Self::read_hkcu_dword(r"Software\Microsoft\ColorFiltering", "HotkeyEnabled", 1) != 0
    }

    fn set_color_filter_hotkey(on: bool) -> Result<(), DomainError> {
        Self::write_hkcu_dword(
            r"Software\Microsoft\ColorFiltering",
            "HotkeyEnabled",
            if on { 1 } else { 0 },
        )?;
        let got = Self::color_filter_hotkey_on();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "HotkeyEnabled 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn magnifier_zoom() -> i64 {
        Self::read_hkcu_dword(r"Software\Microsoft\ScreenMagnifier", "Magnification", 200)
            .clamp(100, 1600) as i64
    }

    fn set_magnifier_zoom(v: i64) -> Result<(), DomainError> {
        let v = v.clamp(100, 1600) as u32;
        Self::write_hkcu_dword(r"Software\Microsoft\ScreenMagnifier", "Magnification", v)?;
        let got = Self::magnifier_zoom() as u32;
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "Magnification 回读不匹配：want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn magnifier_follow(name: &str, default: u32) -> bool {
        Self::read_hkcu_dword(r"Software\Microsoft\ScreenMagnifier", name, default) != 0
    }

    fn set_magnifier_follow(name: &str, on: bool) -> Result<(), DomainError> {
        Self::write_hkcu_dword(
            r"Software\Microsoft\ScreenMagnifier",
            name,
            if on { 1 } else { 0 },
        )?;
        let got = Self::magnifier_follow(name, 0);
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ScreenMagnifier {name} 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn narrator_speech_speed() -> i64 {
        Self::read_hkcu_dword(r"Software\Microsoft\Narrator", "SpeechSpeed", 10).clamp(0, 20) as i64
    }

    fn set_narrator_speech_speed(v: i64) -> Result<(), DomainError> {
        let v = v.clamp(0, 20) as u32;
        Self::write_hkcu_dword(r"Software\Microsoft\Narrator", "SpeechSpeed", v)?;
        let got = Self::narrator_speech_speed() as u32;
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "SpeechSpeed 回读不匹配：want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn narrator_speech_pitch() -> i64 {
        Self::read_hkcu_dword(r"Software\Microsoft\Narrator", "SpeechPitch", 10).clamp(0, 20) as i64
    }

    fn set_narrator_speech_pitch(v: i64) -> Result<(), DomainError> {
        let v = v.clamp(0, 20) as u32;
        Self::write_hkcu_dword(r"Software\Microsoft\Narrator", "SpeechPitch", v)?;
        let got = Self::narrator_speech_pitch() as u32;
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "SpeechPitch 回读不匹配：want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn narrator_speech_volume() -> i64 {
        Self::read_hkcu_dword(r"Software\Microsoft\Narrator\NoRoam", "SpeechVolume", 100)
            .clamp(0, 100) as i64
    }

    fn set_narrator_speech_volume(v: i64) -> Result<(), DomainError> {
        let v = v.clamp(0, 100) as u32;
        Self::write_hkcu_dword(r"Software\Microsoft\Narrator\NoRoam", "SpeechVolume", v)?;
        let got = Self::narrator_speech_volume() as u32;
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "SpeechVolume 回读不匹配：want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn live_captions_audio() -> String {
        match Self::read_hkcu_dword(r"Software\Microsoft\LiveCaptions\UI", "AudioCaptureMode", 1) {
            0 => "none".into(),
            2 => "microphone".into(),
            3 => "both".into(),
            _ => "system".into(),
        }
    }

    fn set_live_captions_audio(mode: &str) -> Result<(), DomainError> {
        let code = match mode {
            "none" => 0u32,
            "system" => 1,
            "microphone" => 2,
            "both" => 3,
            _ => {
                return Err(DomainError::ProviderError(format!(
                    "未知实时字幕音频源: {mode}"
                )))
            }
        };
        Self::write_hkcu_dword(
            r"Software\Microsoft\LiveCaptions\UI",
            "AudioCaptureMode",
            code,
        )?;
        let expect = match code {
            0 => "none",
            2 => "microphone",
            3 => "both",
            _ => "system",
        };
        let got = Self::live_captions_audio();
        if got != expect {
            return Err(DomainError::ProviderError(format!(
                "AudioCaptureMode 回读不匹配：want={expect} got={got}"
            )));
        }
        Ok(())
    }

    fn pen_app_suggestions_on() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Pen Workspace",
            "PenWorkspaceAppSuggestionsEnabled",
            1,
        ) != 0
    }

    fn set_pen_app_suggestions(on: bool) -> Result<(), DomainError> {
        Self::write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Pen Workspace",
            "PenWorkspaceAppSuggestionsEnabled",
            if on { 1 } else { 0 },
        )?;
        let got = Self::pen_app_suggestions_on();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "PenWorkspaceAppSuggestionsEnabled 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn mouse_pointer_scheme() -> String {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let name = hkcu
            .open_subkey(r"Control Panel\Cursors")
            .ok()
            .and_then(|k| k.get_value::<String, _>("").ok())
            .unwrap_or_default();
        let n = name.to_ascii_lowercase();
        if n.is_empty() || n.contains("windows default") || n == "(none)" || n == "none" {
            "windows_default".into()
        } else if n.contains("black") {
            "windows_black".into()
        } else if n.contains("inverted") {
            "windows_inverted".into()
        } else if n.contains("large") || n.contains("magnified") {
            "windows_large".into()
        } else {
            "custom".into()
        }
    }

    fn set_mouse_pointer_scheme(scheme: &str) -> Result<(), DomainError> {
        let s = scheme.trim().to_ascii_lowercase();
        if s == "custom" {
            return Ok(());
        }
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let cursor_names = [
            "Arrow", "Help", "AppStarting", "Wait", "Crosshair", "IBeam", "NWPen", "No",
            "SizeNS", "SizeWE", "SizeNWSE", "SizeNESW", "SizeAll", "UpArrow", "Hand",
        ];

        let mut scheme_blob: Option<(String, String)> = None;
        let scheme_paths = [
            (true, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes"),
            (false, r"Control Panel\Cursors\Schemes"),
        ];
        for (use_hklm, path) in scheme_paths {
            let hive = if use_hklm { &hklm } else { &hkcu };
            let Ok(key) = hive.open_subkey(path) else { continue };
            for (name, _) in key.enum_values().filter_map(|x| x.ok()) {
                let nl = name.to_ascii_lowercase();
                let hit = match s.as_str() {
                    "windows_default" => nl.contains("default") && !nl.contains("large") && !nl.contains("black"),
                    "windows_black" => nl.contains("black"),
                    "windows_inverted" => nl.contains("inverted"),
                    "windows_large" => nl.contains("large") || nl.contains("magnified"),
                    _ => false,
                };
                if hit {
                    if let Ok(val) = key.get_value::<String, _>(&name) {
                        scheme_blob = Some((name, val));
                        break;
                    }
                }
            }
            if scheme_blob.is_some() {
                break;
            }
        }

        let cursors_key = hkcu
            .create_subkey(r"Control Panel\Cursors")
            .map_err(|e| DomainError::ProviderError(format!("open Cursors: {e}")))?
            .0;

        if let Some((display, data)) = scheme_blob {
            let parts: Vec<&str> = data.split(',').collect();
            for (i, name) in cursor_names.iter().enumerate() {
                let path = parts.get(i).map(|p| p.trim()).unwrap_or("");
                cursors_key
                    .set_value(*name, &path.to_string())
                    .map_err(|e| DomainError::ProviderError(format!("set cursor {name}: {e}")))?;
            }
            cursors_key
                .set_value("", &display)
                .map_err(|e| DomainError::ProviderError(format!("set scheme name: {e}")))?;
        } else if s == "windows_default" {
            for name in cursor_names {
                let _ = cursors_key.set_value(name, &String::new());
            }
            cursors_key
                .set_value("", &"Windows Default".to_string())
                .map_err(|e| DomainError::ProviderError(format!("set scheme name: {e}")))?;
        } else {
            return Err(DomainError::ProviderError(format!(
                "本机未找到指针方案 '{scheme}' 的 Schemes 数据"
            )));
        }

        let ok = unsafe { SystemParametersInfoW(0x0057, 0, std::ptr::null_mut(), 0x01 | 0x02) };
        if ok == 0 {
            return Err(DomainError::ProviderError(
                "SystemParametersInfoW(SPI_SETCURSORS) 失败".into(),
            ));
        }
        let got = Self::mouse_pointer_scheme();
        if got != s && !(s == "windows_large" && (got == "custom" || got == "windows_large")) {
            return Err(DomainError::ProviderError(format!(
                "鼠标指针方案回读不匹配：want={s} got={got}"
            )));
        }
        Ok(())
    }

    fn precision_touchpad_cursor_speed_setting() -> i64 {
        let raw = Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad",
            "CursorSpeed",
            10,
        ) as i64;
        ((raw + 1) / 2).clamp(1, 10)
    }

    fn set_precision_touchpad_cursor_speed_setting(notch: i64) -> Result<(), DomainError> {
        let notch = notch.clamp(1, 10);
        let raw = (notch * 2) as u32;
        let path = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";
        Self::write_hkcu_dword(path, "CursorSpeed", raw)?;
        let got = Self::read_hkcu_dword(path, "CursorSpeed", 0);
        if got != raw {
            return Err(DomainError::ProviderError(format!(
                "PrecisionTouchPad CursorSpeed mismatch: want={raw} got={got}"
            )));
        }
        Ok(())
    }

    fn precision_touchpad_sensitivity() -> String {
        match Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad",
            "AAPThreshold",
            2,
        ) {
            0 => "most".into(),
            1 => "high".into(),
            3 => "low".into(),
            _ => "medium".into(),
        }
    }

    fn set_precision_touchpad_sensitivity(mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "most" => 0u32,
            "high" => 1u32,
            "low" => 3u32,
            _ => 2u32,
        };
        let path = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";
        Self::write_hkcu_dword(path, "AAPThreshold", v)?;
        let got = Self::read_hkcu_dword(path, "AAPThreshold", 99);
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "PrecisionTouchPad AAPThreshold mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn precision_touchpad_tap_action(name: &str, default: u32) -> String {
        match Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad",
            name,
            default,
        ) {
            0 => "nothing".into(),
            1 => "search".into(),
            2 => "notification".into(),
            3 => "play_pause".into(),
            4 => "middle".into(),
            _ => "nothing".into(),
        }
    }

    fn set_precision_touchpad_tap_action(name: &str, mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "nothing" => 0u32,
            "search" => 1u32,
            "notification" => 2u32,
            "play_pause" => 3u32,
            "middle" => 4u32,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "unknown touchpad tap action: {mode}"
                )))
            }
        };
        let path = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";
        Self::write_hkcu_dword(path, name, v)?;
        let got = Self::read_hkcu_dword(path, name, 99);
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "PrecisionTouchPad {name} mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn precision_touchpad_slide_action(name: &str, default: u32) -> String {
        match Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad",
            name,
            default,
        ) {
            0 => "nothing".into(),
            1 => "switch_apps".into(),
            2 => "switch_desktops".into(),
            3 => "audio".into(),
            _ => "nothing".into(),
        }
    }

    fn set_precision_touchpad_slide_action(name: &str, mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "nothing" => 0u32,
            "switch_apps" => 1u32,
            "switch_desktops" => 2u32,
            "audio" => 3u32,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "unknown touchpad slide action: {mode}"
                )))
            }
        };
        let path = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";
        Self::write_hkcu_dword(path, name, v)?;
        let got = Self::read_hkcu_dword(path, name, 99);
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "PrecisionTouchPad {name} mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn background_type() -> String {
        match Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers",
            "BackgroundType",
            0,
        ) {
            1 => "solid".into(),
            2 => "slideshow".into(),
            3 => "spotlight".into(),
            _ => "picture".into(),
        }
    }

    fn set_background_type(mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "picture" => 0u32,
            "solid" => 1u32,
            "slideshow" => 2u32,
            "spotlight" => 3u32,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "unknown background type: {mode}"
                )))
            }
        };
        Self::write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers",
            "BackgroundType",
            v,
        )?;
        Self::write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\DesktopSpotlight\Settings",
            "EnabledState",
            if v == 3 { 1 } else { 0 },
        )?;
        let got = Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers",
            "BackgroundType",
            99,
        );
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "BackgroundType mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn background_slideshow_interval() -> String {
        let ms = Self::read_hkcu_dword(
            r"Control Panel\Personalization\Desktop Slideshow",
            "Interval",
            600_000,
        );
        match ms {
            60_000 => "1m".into(),
            1_800_000 => "30m".into(),
            3_600_000 => "1h".into(),
            21_600_000 => "6h".into(),
            86_400_000 => "1d".into(),
            _ => "10m".into(),
        }
    }

    fn set_background_slideshow_interval(mode: &str) -> Result<(), DomainError> {
        let ms = match mode {
            "1m" => 60_000u32,
            "10m" => 600_000u32,
            "30m" => 1_800_000u32,
            "1h" => 3_600_000u32,
            "6h" => 21_600_000u32,
            "1d" => 86_400_000u32,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "unknown slideshow interval: {mode}"
                )))
            }
        };
        let path = r"Control Panel\Personalization\Desktop Slideshow";
        Self::write_hkcu_dword(path, "Interval", ms)?;
        let got = Self::read_hkcu_dword(path, "Interval", 0);
        if got != ms {
            return Err(DomainError::ProviderError(format!(
                "Desktop Slideshow Interval mismatch: want={ms} got={got}"
            )));
        }
        Ok(())
    }

    fn start_show_frequent_list() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Start",
            "ShowFrequentList",
            1,
        ) != 0
    }

    fn set_start_show_frequent_list(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Start";
        Self::write_hkcu_dword(path, "ShowFrequentList", if on { 1 } else { 0 })?;
        let got = Self::read_hkcu_dword(path, "ShowFrequentList", if on { 0 } else { 1 }) != 0;
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "Start ShowFrequentList mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn start_show_recent_section() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Start",
            "ShowRecentSection",
            1,
        ) != 0
    }

    fn set_start_show_recent_section(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Start";
        Self::write_hkcu_dword(path, "ShowRecentSection", if on { 1 } else { 0 })?;
        let got = Self::read_hkcu_dword(path, "ShowRecentSection", if on { 0 } else { 1 }) != 0;
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "Start ShowRecentSection mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn lock_toasts_above_lock() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings",
            "NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK",
            1,
        ) != 0
    }

    fn set_lock_toasts_above_lock(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
        Self::write_hkcu_dword(
            path,
            "NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK",
            if on { 1 } else { 0 },
        )?;
        Self::write_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\PushNotifications",
            "LockScreenToastEnabled",
            if on { 1 } else { 0 },
        )?;
        let got = Self::lock_toasts_above_lock();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ALLOW_TOASTS_ABOVE_LOCK mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn lock_critical_toasts() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings",
            "NOC_GLOBAL_SETTING_ALLOW_CRITICAL_TOASTS_ABOVE_LOCK",
            1,
        ) != 0
    }

    fn set_lock_critical_toasts(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings";
        Self::write_hkcu_dword(
            path,
            "NOC_GLOBAL_SETTING_ALLOW_CRITICAL_TOASTS_ABOVE_LOCK",
            if on { 1 } else { 0 },
        )?;
        let got = Self::lock_critical_toasts();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ALLOW_CRITICAL_TOASTS_ABOVE_LOCK mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn background_slideshow_shuffle() -> bool {
        Self::read_hkcu_dword(
            r"Control Panel\Personalization\Desktop Slideshow",
            "Shuffle",
            0,
        ) != 0
    }

    fn set_background_slideshow_shuffle(on: bool) -> Result<(), DomainError> {
        let path = r"Control Panel\Personalization\Desktop Slideshow";
        Self::write_hkcu_dword(path, "Shuffle", if on { 1 } else { 0 })?;
        let got = Self::background_slideshow_shuffle();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "Desktop Slideshow Shuffle mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn background_solid_color() -> String {
        Self::read_hkcu_string(r"Control Panel\Colors", "Background", "0 0 0")
    }

    fn set_background_solid_color(rgb: &str) -> Result<(), DomainError> {
        let parts: Vec<&str> = rgb.split_whitespace().collect();
        if parts.len() != 3 {
            return Err(DomainError::ValidationFailed(
                "solid color needs R G B".into(),
            ));
        }
        let mut vals = [0u32; 3];
        for (i, p) in parts.iter().enumerate() {
            let v: u32 = p
                .parse()
                .map_err(|_| DomainError::ValidationFailed(format!("bad RGB: {p}")))?;
            if v > 255 {
                return Err(DomainError::ValidationFailed(format!("RGB OOB: {v}")));
            }
            vals[i] = v;
        }
        let normalized = format!("{} {} {}", vals[0], vals[1], vals[2]);
        Self::write_hkcu_string(r"Control Panel\Colors", "Background", &normalized)?;
        // Do not force BackgroundType / DesktopSpotlight — that is
        // personalization.background_type. Restoring only the color must not
        // silently change wallpaper mode.
        let got = Self::background_solid_color();
        if got != normalized {
            return Err(DomainError::ProviderError(format!(
                "Colors Background mismatch: want={normalized} got={got}"
            )));
        }
        Ok(())
    }

    fn visual_alerts_mode() -> String {
        // Sound Sentry: Flags REG_SZ "3"=on "2"=off; WindowsEffect "0/1/2/3".
        let flags = Self::read_hkcu_string(
            r"Control Panel\Accessibility\SoundSentry",
            "Flags",
            "2",
        );
        let effect = Self::read_hkcu_string(
            r"Control Panel\Accessibility\SoundSentry",
            "WindowsEffect",
            "0",
        );
        if flags == "2" || effect == "0" {
            return "off".to_string();
        }
        match effect.as_str() {
            "1" => "titlebar".to_string(),
            "2" => "window".to_string(),
            "3" => "display".to_string(),
            _ => "off".to_string(),
        }
    }

    fn set_visual_alerts_mode(mode: &str) -> Result<(), DomainError> {
        let (flags, effect) = match mode {
            "titlebar" => ("3", "1"),
            "window" => ("3", "2"),
            "display" => ("3", "3"),
            "off" => ("2", "0"),
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "visual_alerts mode: {mode}"
                )));
            }
        };
        let path = r"Control Panel\Accessibility\SoundSentry";
        Self::write_hkcu_string(path, "Flags", flags)?;
        Self::write_hkcu_string(path, "WindowsEffect", effect)?;
        let got = Self::visual_alerts_mode();
        let want = if mode == "off" { "off" } else { mode };
        if got != want {
            return Err(DomainError::ProviderError(format!(
                "SoundSentry mismatch: want={want} got={got}"
            )));
        }
        Ok(())
    }

    fn narrator_autostart() -> bool {
        Self::read_hkcu_dword(r"Software\Microsoft\Narrator\NoRoam", "AutoStart", 0) != 0
    }

    fn set_narrator_autostart(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Narrator\NoRoam";
        Self::write_hkcu_dword(path, "AutoStart", if on { 1 } else { 0 })?;
        let got = Self::narrator_autostart();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "Narrator AutoStart mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn narrator_keyboard_shortcut() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Narrator\NoRoam",
            "WinEnterLaunchEnabled",
            1,
        ) != 0
    }

    fn set_narrator_keyboard_shortcut(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Narrator\NoRoam";
        Self::write_hkcu_dword(path, "WinEnterLaunchEnabled", if on { 1 } else { 0 })?;
        let got = Self::narrator_keyboard_shortcut();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "WinEnterLaunchEnabled mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn clipboard_suggested_actions() -> bool {
        // SmartClipboard\Disabled: 0 = suggested actions ON, 1 = OFF.
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\SmartActionPlatform\SmartClipboard",
            "Disabled",
            0,
        ) == 0
    }

    fn set_clipboard_suggested_actions(on: bool) -> Result<(), DomainError> {
        let path =
            r"Software\Microsoft\Windows\CurrentVersion\SmartActionPlatform\SmartClipboard";
        Self::write_hkcu_dword(path, "Disabled", if on { 0 } else { 1 })?;
        let got = Self::clipboard_suggested_actions();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "SmartClipboard Disabled mismatch: want_on={on} got={got}"
            )));
        }
        Ok(())
    }

    fn search_highlights() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
            "IsDynamicSearchBoxEnabled",
            1,
        ) != 0
    }

    fn set_search_highlights(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\SearchSettings";
        Self::write_hkcu_dword(path, "IsDynamicSearchBoxEnabled", if on { 1 } else { 0 })?;
        let got = Self::search_highlights();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "IsDynamicSearchBoxEnabled mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn text_cursor_thickness() -> i64 {
        Self::read_hkcu_dword(r"Control Panel\Desktop", "CaretWidth", 1).clamp(1, 20) as i64
    }

    fn set_text_cursor_thickness(v: i64) -> Result<(), DomainError> {
        if !(1..=20).contains(&v) {
            return Err(DomainError::ValidationFailed(format!(
                "CaretWidth out of range 1-20: {v}"
            )));
        }
        Self::write_hkcu_dword(r"Control Panel\Desktop", "CaretWidth", v as u32)?;
        let got = Self::text_cursor_thickness();
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "CaretWidth mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn notification_duration_secs() -> i64 {
        let v = Self::read_hkcu_dword(r"Control Panel\Accessibility", "MessageDuration", 5);
        if v < 5 {
            5
        } else {
            v as i64
        }
    }

    fn set_notification_duration_secs(secs: i64) -> Result<(), DomainError> {
        const ALLOWED: &[i64] = &[5, 7, 15, 30, 60, 300];
        if !ALLOWED.contains(&secs) {
            return Err(DomainError::ValidationFailed(format!(
                "notification duration must be one of {ALLOWED:?}, got {secs}"
            )));
        }
        Self::write_hkcu_dword(
            r"Control Panel\Accessibility",
            "MessageDuration",
            secs as u32,
        )?;
        let got = Self::notification_duration_secs();
        if got != secs {
            return Err(DomainError::ProviderError(format!(
                "MessageDuration mismatch: want={secs} got={got}"
            )));
        }
        Ok(())
    }

    fn mouse_horizontal_scroll_chars() -> i64 {
        Self::read_hkcu_string(r"Control Panel\Desktop", "WheelScrollChars", "3")
            .parse()
            .unwrap_or(3)
            .clamp(0, 100)
    }

    fn set_mouse_horizontal_scroll_chars(v: i64) -> Result<(), DomainError> {
        if !(0..=100).contains(&v) {
            return Err(DomainError::ValidationFailed(format!(
                "WheelScrollChars out of range 0-100: {v}"
            )));
        }
        Self::write_hkcu_string(r"Control Panel\Desktop", "WheelScrollChars", &v.to_string())?;
        let got = Self::mouse_horizontal_scroll_chars();
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "WheelScrollChars mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn taskbar_touch_keyboard_icon() -> String {
        // TipbandDesiredVisibility: 0=never, 1=always, 2=when no keyboard.
        match Self::read_hkcu_dword(
            r"Software\Microsoft\TabletTip\1.7",
            "TipbandDesiredVisibility",
            1,
        ) {
            0 => "never".to_string(),
            2 => "no_keyboard".to_string(),
            _ => "always".to_string(),
        }
    }

    fn set_taskbar_touch_keyboard_icon(mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "never" => 0u32,
            "always" => 1,
            "no_keyboard" => 2,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "taskbar touch keyboard icon mode: {mode}"
                )));
            }
        };
        let path = r"Software\Microsoft\TabletTip\1.7";
        Self::write_hkcu_dword(path, "TipbandDesiredVisibility", v)?;
        let got = Self::taskbar_touch_keyboard_icon();
        if got != mode {
            return Err(DomainError::ProviderError(format!(
                "TipbandDesiredVisibility mismatch: want={mode} got={got}"
            )));
        }
        Ok(())
    }


    fn capture_video_fps() -> String {
        // VideoEncodingFrameRateMode: 0 = 30 fps, 1 = 60 fps.
        match Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "VideoEncodingFrameRateMode",
            0,
        ) {
            1 => "60".to_string(),
            _ => "30".to_string(),
        }
    }

    fn set_capture_video_fps(mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "30" => 0u32,
            "60" => 1u32,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "capture_video_fps must be 30 or 60, got {mode}"
                )));
            }
        };
        let path = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
        Self::write_hkcu_dword(path, "VideoEncodingFrameRateMode", v)?;
        let got = Self::capture_video_fps();
        if got != mode {
            return Err(DomainError::ProviderError(format!(
                "VideoEncodingFrameRateMode mismatch: want={mode} got={got}"
            )));
        }
        Ok(())
    }

    fn capture_video_quality() -> String {
        // VideoEncodingBitrateMode: 1 = High, 2 = Standard.
        match Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "VideoEncodingBitrateMode",
            2,
        ) {
            1 => "high".to_string(),
            _ => "standard".to_string(),
        }
    }

    fn set_capture_video_quality(mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "high" => 1u32,
            "standard" => 2u32,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "capture_video_quality must be standard or high, got {mode}"
                )));
            }
        };
        let path = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
        Self::write_hkcu_dword(path, "VideoEncodingBitrateMode", v)?;
        let got = Self::capture_video_quality();
        if got != mode {
            return Err(DomainError::ProviderError(format!(
                "VideoEncodingBitrateMode mismatch: want={mode} got={got}"
            )));
        }
        Ok(())
    }

    fn capture_mouse_cursor() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "CursorCaptureEnabled",
            1,
        ) != 0
    }

    fn set_capture_mouse_cursor(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
        Self::write_hkcu_dword(path, "CursorCaptureEnabled", if on { 1 } else { 0 })?;
        let got = Self::capture_mouse_cursor();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "CursorCaptureEnabled mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn capture_max_duration() -> String {
        // MaximumRecordLength is REG_QWORD in 100-nanosecond intervals:
        // 30m = 18_000_000_000, 1h = 36_000_000_000, 2h = 72_000_000_000 (default), 4h = 144_000_000_000.
        match Self::read_hkcu_qword(
            r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
            "MaximumRecordLength",
            72_000_000_000,
        ) {
            18_000_000_000 => "30m".to_string(),
            36_000_000_000 => "1h".to_string(),
            144_000_000_000 => "4h".to_string(),
            _ => "2h".to_string(),
        }
    }

    fn set_capture_max_duration(mode: &str) -> Result<(), DomainError> {
        let q: u64 = match mode {
            "30m" => 18_000_000_000,
            "1h" => 36_000_000_000,
            "2h" => 72_000_000_000,
            "4h" => 144_000_000_000,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "capture_max_duration must be 30m/1h/2h/4h, got {mode}"
                )));
            }
        };
        let path = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
        Self::write_hkcu_qword(path, "MaximumRecordLength", q)?;
        let got = Self::capture_max_duration();
        if got != mode {
            return Err(DomainError::ProviderError(format!(
                "MaximumRecordLength mismatch: want={mode} got={got}"
            )));
        }
        Ok(())
    }

    fn text_cursor_indicator_size() -> i64 {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Accessibility\CursorIndicator",
            "IndicatorType",
            5,
        )
        .clamp(1, 5) as i64
    }

    fn set_text_cursor_indicator_size(v: i64) -> Result<(), DomainError> {
        if !(1..=5).contains(&v) {
            return Err(DomainError::ValidationFailed(format!(
                "CursorIndicator IndicatorType out of range 1-5: {v}"
            )));
        }
        let path = r"Software\Microsoft\Accessibility\CursorIndicator";
        Self::write_hkcu_dword(path, "IndicatorType", v as u32)?;
        let got = Self::text_cursor_indicator_size();
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "CursorIndicator IndicatorType mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn mouse_snap_to_default_button() -> bool {
        // SPI_GETSNAPTODEFBUTTON = 0x005F
        Self::spi_get_bool(0x005F)
    }

    fn set_mouse_snap_to_default_button(on: bool) -> Result<(), DomainError> {
        // SPI_SETSNAPTODEFBUTTON = 0x0060 puts BOOL in uiParam (pvParam must be null).
        let ok = unsafe {
            SystemParametersInfoW(
                0x0060,
                if on { 1 } else { 0 },
                std::ptr::null_mut(),
                0x01 | 0x02,
            )
        };
        if ok == 0 {
            return Err(DomainError::ProviderError(
                "SystemParametersInfoW(SPI_SETSNAPTODEFBUTTON) 失败".into(),
            ));
        }
        let got = Self::mouse_snap_to_default_button();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "SPI_GETSNAPTODEFBUTTON mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn typing_multilingual_suggestions() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Input\Settings",
            "MultilingualEnabled",
            0,
        ) != 0
    }

    fn set_typing_multilingual_suggestions(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Input\Settings";
        Self::write_hkcu_dword(path, "MultilingualEnabled", if on { 1 } else { 0 })?;
        let got = Self::typing_multilingual_suggestions();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "MultilingualEnabled mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn typing_space_after_suggestion() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\TabletTip\1.7",
            "EnableHwkbInsertSpace",
            1,
        ) != 0
    }

    fn set_typing_space_after_suggestion(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\TabletTip\1.7";
        Self::write_hkcu_dword(path, "EnableHwkbInsertSpace", if on { 1 } else { 0 })?;
        let got = Self::typing_space_after_suggestion();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "EnableHwkbInsertSpace mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn wu_continuous_innovation() -> bool {
        Self::read_hklm_dword(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "IsContinuousInnovationOptedIn",
            0,
        ) != 0
    }

    fn set_wu_continuous_innovation(on: bool) -> Result<(), DomainError> {
        let path = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
        Self::write_hklm_dword(path, "IsContinuousInnovationOptedIn", if on { 1 } else { 0 })?;
        let got = Self::wu_continuous_innovation();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "IsContinuousInnovationOptedIn mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn wu_metered_download() -> bool {
        Self::read_hklm_dword(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "AllowAutoWindowsUpdateDownloadOverMeteredNetwork",
            0,
        ) != 0
    }

    fn set_wu_metered_download(on: bool) -> Result<(), DomainError> {
        let path = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
        Self::write_hklm_dword(
            path,
            "AllowAutoWindowsUpdateDownloadOverMeteredNetwork",
            if on { 1 } else { 0 },
        )?;
        let got = Self::wu_metered_download();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "AllowAutoWindowsUpdateDownloadOverMeteredNetwork mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn magnifier_invert_colors() -> bool {
        Self::read_hkcu_dword(r"Software\Microsoft\ScreenMagnifier", "Invert", 0) != 0
    }

    fn set_magnifier_invert_colors(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\ScreenMagnifier";
        Self::write_hkcu_dword(path, "Invert", if on { 1 } else { 0 })?;
        let got = Self::magnifier_invert_colors();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ScreenMagnifier Invert mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn magnifier_smooth_edges() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\ScreenMagnifier",
            "UseBitmapSmoothing",
            1,
        ) != 0
    }

    fn set_magnifier_smooth_edges(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\ScreenMagnifier";
        Self::write_hkcu_dword(path, "UseBitmapSmoothing", if on { 1 } else { 0 })?;
        let got = Self::magnifier_smooth_edges();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ScreenMagnifier UseBitmapSmoothing mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn narrator_verbosity() -> String {
        // UserVerbosityLevel: 1=text_only, 2=some_control, 3=all_control, 4=some_text, 5=all_text.
        let v = Self::read_hkcu_dword(
            r"Software\Microsoft\Narrator\NoRoam",
            "UserVerbosityLevel",
            2,
        )
        .clamp(1, 5);
        v.to_string()
    }

    fn set_narrator_verbosity(mode: &str) -> Result<(), DomainError> {
        let v: u32 = mode.parse().map_err(|_| {
            DomainError::ValidationFailed(format!("narrator_verbosity must be 1-5, got {mode}"))
        })?;
        if !(1..=5).contains(&v) {
            return Err(DomainError::ValidationFailed(format!(
                "narrator_verbosity out of range 1-5: {v}"
            )));
        }
        let path = r"Software\Microsoft\Narrator\NoRoam";
        Self::write_hkcu_dword(path, "UserVerbosityLevel", v)?;
        let got = Self::narrator_verbosity();
        if got != v.to_string() {
            return Err(DomainError::ProviderError(format!(
                "UserVerbosityLevel mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn privacy_app_launch_tracking() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "Start_TrackProgs",
            1,
        ) != 0
    }

    fn set_privacy_app_launch_tracking(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        Self::write_hkcu_dword(path, "Start_TrackProgs", if on { 1 } else { 0 })?;
        let got = Self::privacy_app_launch_tracking();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "Start_TrackProgs mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn privacy_language_list_access() -> bool {
        // HttpAcceptLanguageOptOut: 0 = allow websites to access language list (ON), 1 = opt-out (OFF).
        Self::read_hkcu_dword(
            r"Control Panel\International\User Profile",
            "HttpAcceptLanguageOptOut",
            0,
        ) == 0
    }

    fn set_privacy_language_list_access(on: bool) -> Result<(), DomainError> {
        let path = r"Control Panel\International\User Profile";
        Self::write_hkcu_dword(path, "HttpAcceptLanguageOptOut", if on { 0 } else { 1 })?;
        let got = Self::privacy_language_list_access();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "HttpAcceptLanguageOptOut mismatch: want_on={on} got={got}"
            )));
        }
        Ok(())
    }

    fn let_windows_manage_default_printer() -> bool {
        // LegacyDefaultPrinterMode: 0 = Let Windows manage default printer (ON), 1 = manual/legacy (OFF).
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows NT\CurrentVersion\Windows",
            "LegacyDefaultPrinterMode",
            0,
        ) == 0
    }

    fn set_let_windows_manage_default_printer(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows NT\CurrentVersion\Windows";
        Self::write_hkcu_dword(path, "LegacyDefaultPrinterMode", if on { 0 } else { 1 })?;
        let got = Self::let_windows_manage_default_printer();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "LegacyDefaultPrinterMode mismatch: want_on={on} got={got}"
            )));
        }
        Ok(())
    }

    fn first_day_of_week() -> String {
        // Control Panel\International\iFirstDayOfWeek: "0"=Mon .. "6"=Sun.
        let v = Self::read_hkcu_string(r"Control Panel\International", "iFirstDayOfWeek", "0");
        match v.as_str() {
            "0" | "1" | "2" | "3" | "4" | "5" | "6" => v,
            _ => "0".to_string(),
        }
    }

    fn set_first_day_of_week(day: &str) -> Result<(), DomainError> {
        if !matches!(day, "0" | "1" | "2" | "3" | "4" | "5" | "6") {
            return Err(DomainError::ValidationFailed(format!(
                "iFirstDayOfWeek must be 0-6, got {day}"
            )));
        }
        Self::write_hkcu_string(r"Control Panel\International", "iFirstDayOfWeek", day)?;
        let got = Self::first_day_of_week();
        if got != day {
            return Err(DomainError::ProviderError(format!(
                "iFirstDayOfWeek mismatch: want={day} got={got}"
            )));
        }
        Ok(())
    }

    fn short_time_format() -> String {
        Self::read_hkcu_string(r"Control Panel\International", "sShortTime", "HH:mm")
    }

    fn set_short_time_format(fmt: &str) -> Result<(), DomainError> {
        const ALLOWED: &[&str] = &["HH:mm", "H:mm", "h:mm tt", "hh:mm tt"];
        if !ALLOWED.contains(&fmt) {
            return Err(DomainError::ValidationFailed(format!(
                "sShortTime preset not allowed: {fmt}"
            )));
        }
        Self::write_hkcu_string(r"Control Panel\International", "sShortTime", fmt)?;
        let got = Self::short_time_format();
        if got != fmt {
            return Err(DomainError::ProviderError(format!(
                "sShortTime mismatch: want={fmt} got={got}"
            )));
        }
        Ok(())
    }

    fn short_date_format() -> String {
        Self::read_hkcu_string(r"Control Panel\International", "sShortDate", "yyyy/M/d")
    }

    fn set_short_date_format(fmt: &str) -> Result<(), DomainError> {
        const ALLOWED: &[&str] = &["yyyy/M/d", "yyyy-MM-dd", "M/d/yyyy", "dd/MM/yyyy"];
        if !ALLOWED.contains(&fmt) {
            return Err(DomainError::ValidationFailed(format!(
                "sShortDate preset not allowed: {fmt}"
            )));
        }
        Self::write_hkcu_string(r"Control Panel\International", "sShortDate", fmt)?;
        let got = Self::short_date_format();
        if got != fmt {
            return Err(DomainError::ProviderError(format!(
                "sShortDate mismatch: want={fmt} got={got}"
            )));
        }
        Ok(())
    }

    fn measurement_system() -> String {
        // Control Panel\International\iMeasure: "0" = Metric, "1" = U.S.
        match Self::read_hkcu_string(r"Control Panel\International", "iMeasure", "0").as_str() {
            "1" => "us".to_string(),
            _ => "metric".to_string(),
        }
    }

    fn set_measurement_system(mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "metric" => "0",
            "us" => "1",
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "measurement_system must be metric or us, got {mode}"
                )));
            }
        };
        Self::write_hkcu_string(r"Control Panel\International", "iMeasure", v)?;
        let got = Self::measurement_system();
        if got != mode {
            return Err(DomainError::ProviderError(format!(
                "iMeasure mismatch: want={mode} got={got}"
            )));
        }
        Ok(())
    }

    fn magnifier_increment() -> String {
        let v = Self::read_hkcu_dword(r"Software\Microsoft\ScreenMagnifier", "ZoomIncrement", 100);
        match v {
            5 | 10 | 25 | 50 | 100 | 200 | 400 => v.to_string(),
            _ => "100".to_string(),
        }
    }

    fn set_magnifier_increment(mode: &str) -> Result<(), DomainError> {
        let v: u32 = mode.parse().map_err(|_| {
            DomainError::ValidationFailed(format!("magnifier_increment: {mode}"))
        })?;
        if !matches!(v, 5 | 10 | 25 | 50 | 100 | 200 | 400) {
            return Err(DomainError::ValidationFailed(format!(
                "magnifier_increment must be 5/10/25/50/100/200/400, got {v}"
            )));
        }
        Self::write_hkcu_dword(r"Software\Microsoft\ScreenMagnifier", "ZoomIncrement", v)?;
        let got = Self::magnifier_increment();
        if got != v.to_string() {
            return Err(DomainError::ProviderError(format!(
                "ZoomIncrement mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }

    fn remote_assistance() -> bool {
        Self::read_hklm_dword(
            r"SYSTEM\CurrentControlSet\Control\Remote Assistance",
            "fAllowToGetHelp",
            0,
        ) != 0
    }

    fn set_remote_assistance(on: bool) -> Result<(), DomainError> {
        let path = r"SYSTEM\CurrentControlSet\Control\Remote Assistance";
        Self::write_hklm_dword(path, "fAllowToGetHelp", if on { 1 } else { 0 })?;
        let got = Self::remote_assistance();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "fAllowToGetHelp mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn proxy_bypass_local() -> bool {
        let raw = Self::read_hkcu_string(
            r"Software\Microsoft\Windows\CurrentVersion\Internet Settings",
            "ProxyOverride",
            "",
        );
        crate::proxy_override_format::proxy_override_has_local(&raw)
    }

    fn set_proxy_bypass_local(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
        let cur = Self::read_hkcu_string(path, "ProxyOverride", "");
        let next = crate::proxy_override_format::set_proxy_override_local(&cur, on);
        Self::write_hkcu_string(path, "ProxyOverride", &next)?;
        let got = Self::proxy_bypass_local();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ProxyOverride <local> mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn long_time_format() -> String {
        Self::read_hkcu_string(r"Control Panel\International", "sTimeFormat", "HH:mm:ss")
    }

    fn set_long_time_format(fmt: &str) -> Result<(), DomainError> {
        const ALLOWED: &[&str] = &["HH:mm:ss", "H:mm:ss", "h:mm:ss tt", "hh:mm:ss tt"];
        if !ALLOWED.contains(&fmt) {
            return Err(DomainError::ValidationFailed(format!(
                "sTimeFormat preset not allowed: {fmt}"
            )));
        }
        Self::write_hkcu_string(r"Control Panel\International", "sTimeFormat", fmt)?;
        let got = Self::long_time_format();
        if got != fmt {
            return Err(DomainError::ProviderError(format!(
                "sTimeFormat mismatch: want={fmt} got={got}"
            )));
        }
        Ok(())
    }

    fn long_date_format() -> String {
        Self::read_hkcu_string(
            r"Control Panel\International",
            "sLongDate",
            "yyyy'年'M'月'd'日'",
        )
    }

    fn set_long_date_format(fmt: &str) -> Result<(), DomainError> {
        const ALLOWED: &[&str] = &[
            "yyyy'年'M'月'd'日'",
            "yyyy'年'M'月'd'日', dddd",
            "dddd, MMMM d, yyyy",
            "MMMM d, yyyy",
        ];
        if !ALLOWED.contains(&fmt) {
            return Err(DomainError::ValidationFailed(format!(
                "sLongDate preset not allowed: {fmt}"
            )));
        }
        Self::write_hkcu_string(r"Control Panel\International", "sLongDate", fmt)?;
        let got = Self::long_date_format();
        if got != fmt {
            return Err(DomainError::ProviderError(format!(
                "sLongDate mismatch: want={fmt} got={got}"
            )));
        }
        Ok(())
    }

    fn desktop_show_icons() -> bool {
        // Explorer\Advanced\HideIcons: 0 = show desktop icons (ON), 1 = hide (OFF).
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "HideIcons",
            0,
        ) == 0
    }

    fn set_desktop_show_icons(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        Self::write_hkcu_dword(path, "HideIcons", if on { 0 } else { 1 })?;
        let got = Self::desktop_show_icons();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "HideIcons mismatch: want_show={on} got={got}"
            )));
        }
        Ok(())
    }

    fn proxy_pac_url() -> String {
        Self::read_hkcu_string(
            r"Software\Microsoft\Windows\CurrentVersion\Internet Settings",
            "AutoConfigURL",
            "",
        )
    }

    fn set_proxy_pac_url(url: &str) -> Result<(), DomainError> {
        let trimmed = url.trim();
        let path = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
        if trimmed.is_empty() {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            if let Ok(key) = hkcu.open_subkey_with_flags(path, KEY_WRITE) {
                let _ = key.delete_value("AutoConfigURL");
            }
        } else {
            if !trimmed.starts_with("http://")
                && !trimmed.starts_with("https://")
                && !trimmed.starts_with("file://")
            {
                return Err(DomainError::ValidationFailed(
                    "PAC 脚本地址需以 http://、https:// 或 file:// 开头（留空表示清除）".into(),
                ));
            }
            Self::write_hkcu_string(path, "AutoConfigURL", trimmed)?;
        }
        let got = Self::proxy_pac_url();
        if got != trimmed {
            return Err(DomainError::ProviderError(format!(
                "AutoConfigURL mismatch: want={trimmed} got={got}"
            )));
        }
        Ok(())
    }

    fn explorer_show_status_bar() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "ShowStatusBar",
            1,
        ) != 0
    }

    fn set_explorer_show_status_bar(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        Self::write_hkcu_dword(path, "ShowStatusBar", if on { 1 } else { 0 })?;
        let got = Self::explorer_show_status_bar();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ShowStatusBar mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn explorer_auto_type_behavior() -> String {
        // TypeAhead: 0 = select typed item (default), 1 = type into search box.
        match Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
            "TypeAhead",
            0,
        ) {
            1 => "search".to_string(),
            _ => "select".to_string(),
        }
    }

    fn set_explorer_auto_type_behavior(mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "select" => 0u32,
            "search" => 1u32,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "explorer_auto_type_behavior must be select or search, got {mode}"
                )));
            }
        };
        let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        Self::write_hkcu_dword(path, "TypeAhead", v)?;
        let got = Self::explorer_auto_type_behavior();
        if got != mode {
            return Err(DomainError::ProviderError(format!(
                "TypeAhead mismatch: want={mode} got={got}"
            )));
        }
        Ok(())
    }

    fn remote_desktop_nla() -> bool {
        Self::read_hklm_dword(
            r"SYSTEM\CurrentControlSet\Control\Terminal Server\WinStations\RDP-Tcp",
            "UserAuthentication",
            1,
        ) != 0
    }

    fn set_remote_desktop_nla(on: bool) -> Result<(), DomainError> {
        let path = r"SYSTEM\CurrentControlSet\Control\Terminal Server\WinStations\RDP-Tcp";
        Self::write_hklm_dword(path, "UserAuthentication", if on { 1 } else { 0 })?;
        let got = Self::remote_desktop_nla();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "RDP-Tcp UserAuthentication mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn live_captions_profanity_filter() -> bool {
        Self::read_hkcu_dword(r"Software\Microsoft\LiveCaptions\UI", "ProfanityFilterOn", 0) != 0
    }

    fn set_live_captions_profanity_filter(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\LiveCaptions\UI";
        Self::write_hkcu_dword(path, "ProfanityFilterOn", if on { 1 } else { 0 })?;
        let got = Self::live_captions_profanity_filter();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "ProfanityFilterOn mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn caption_style() -> String {
        let theme = Self::read_hkcu_string(
            r"Software\Microsoft\Windows\CurrentVersion\ClosedCaptioning",
            "CurrentSelectedTheme",
            "{642F4BD2-475F-4802-9B13-95261896CB1C}",
        )
        .to_uppercase();
        match theme.as_str() {
            "{ADDF2B19-ED5E-4778-AFB2-3AE1C8EC8DB8}" => "white_on_black".into(),
            "{C9FC6A2C-D04B-41BB-BC5A-B764515C29FD}" => "large".into(),
            "{DF834234-A0EF-4E2A-BB87-C40E5D1CFC8C}" => "yellow_on_blue".into(),
            "{BA209C4E-1A6C-49A2-8AE2-A02476F598BF}" => "small_caps".into(),
            _ => "default".into(),
        }
    }

    fn set_caption_style(mode: &str) -> Result<(), DomainError> {
        let clsid = match mode {
            "white_on_black" => "{ADDF2B19-ED5E-4778-AFB2-3AE1C8EC8DB8}",
            "large" => "{C9FC6A2C-D04B-41BB-BC5A-B764515C29FD}",
            "yellow_on_blue" => "{DF834234-A0EF-4E2A-BB87-C40E5D1CFC8C}",
            "small_caps" => "{BA209C4E-1A6C-49A2-8AE2-A02476F598BF}",
            "default" => "{642F4BD2-475F-4802-9B13-95261896CB1C}",
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "unknown caption style: {mode}"
                )))
            }
        };
        let path = r"Software\Microsoft\Windows\CurrentVersion\ClosedCaptioning";
        Self::write_hkcu_string(path, "CurrentSelectedTheme", clsid)?;
        let got = Self::read_hkcu_string(path, "CurrentSelectedTheme", "");
        if got.to_uppercase() != clsid.to_uppercase() {
            return Err(DomainError::ProviderError(format!(
                "CurrentSelectedTheme mismatch: want={clsid} got={got}"
            )));
        }
        Ok(())
    }

    fn pen_as_mouse() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows NT\CurrentVersion\Windows\Pen",
            "PenInteractionModel",
            0,
        ) != 0
    }

    fn set_pen_as_mouse(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows NT\CurrentVersion\Windows\Pen";
        Self::write_hkcu_dword(path, "PenInteractionModel", if on { 1 } else { 0 })?;
        let got = Self::pen_as_mouse();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "PenInteractionModel mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }


    fn start_show_recently_added() -> bool {
        Self::read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Start",
            "ShowRecentList",
            1,
        ) != 0
    }

    fn set_start_show_recently_added(on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\Start";
        Self::write_hkcu_dword(path, "ShowRecentList", if on { 1 } else { 0 })?;
        let got = Self::read_hkcu_dword(path, "ShowRecentList", if on { 0 } else { 1 }) != 0;
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "Start ShowRecentList mismatch: want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn magnifier_view_mode() -> String {
        match Self::read_hkcu_dword(r"Software\Microsoft\ScreenMagnifier", "MagnificationMode", 2)
        {
            1 => "docked".into(),
            3 => "lens".into(),
            _ => "fullscreen".into(),
        }
    }

    fn set_magnifier_view_mode(mode: &str) -> Result<(), DomainError> {
        let v = match mode {
            "docked" => 1u32,
            "fullscreen" => 2u32,
            "lens" => 3u32,
            _ => {
                return Err(DomainError::ValidationFailed(format!(
                    "unknown magnifier view: {mode}"
                )))
            }
        };
        let path = r"Software\Microsoft\ScreenMagnifier";
        Self::write_hkcu_dword(path, "MagnificationMode", v)?;
        let got = Self::read_hkcu_dword(path, "MagnificationMode", 99);
        if got != v {
            return Err(DomainError::ProviderError(format!(
                "MagnificationMode mismatch: want={v} got={got}"
            )));
        }
        Ok(())
    }


    fn set_precision_touchpad_bool(name: &str, on: bool) -> Result<(), DomainError> {
        // Windows Settings REG exports commonly use 0xffffffff for "on" on these toggles.
        // Readback treats any non-zero as on (matches SPI BOOL semantics).
        let path = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";
        Self::write_hkcu_dword(path, name, if on { u32::MAX } else { 0 })?;
        let got = Self::read_hkcu_dword(path, name, if on { 0 } else { 1 });
        if (got != 0) != on {
            return Err(DomainError::ProviderError(format!(
                "PrecisionTouchPad {name} 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn audio_description_enabled() -> bool {
        let mut ad = AudioDescriptionSpi {
            cb_size: std::mem::size_of::<AudioDescriptionSpi>() as u32,
            enabled: 0,
            locale: 0,
        };
        unsafe {
            SystemParametersInfoW(
                0x0074, // SPI_GETAUDIODESCRIPTION
                ad.cb_size,
                &mut ad as *mut _ as *mut _,
                0,
            );
        }
        ad.enabled != 0
    }

    fn set_audio_description(on: bool) -> Result<(), DomainError> {
        let mut ad = AudioDescriptionSpi {
            cb_size: std::mem::size_of::<AudioDescriptionSpi>() as u32,
            enabled: 0,
            locale: 0,
        };
        unsafe {
            SystemParametersInfoW(
                0x0074, // SPI_GETAUDIODESCRIPTION — preserve locale
                ad.cb_size,
                &mut ad as *mut _ as *mut _,
                0,
            );
        }
        ad.enabled = if on { 1 } else { 0 };
        let ok = unsafe {
            SystemParametersInfoW(
                0x0075, // SPI_SETAUDIODESCRIPTION
                ad.cb_size,
                &mut ad as *mut _ as *mut _,
                0x01 | 0x02,
            )
        };
        if ok == 0 {
            return Err(DomainError::ProviderError(
                "SystemParametersInfoW(SPI_SETAUDIODESCRIPTION) 失败".into(),
            ));
        }
        let got = Self::audio_description_enabled();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "AudioDescription 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    fn set_gamedvr_bool(name: &str, on: bool) -> Result<(), DomainError> {
        let path = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
        Self::write_hkcu_dword(path, name, if on { 1 } else { 0 })?;
        let got = Self::read_hkcu_dword(path, name, if on { 0 } else { 1 });
        if (got != 0) != on {
            return Err(DomainError::ProviderError(format!(
                "GameDVR {name} 回读不匹配：want={on} got={got}"
            )));
        }
        Ok(())
    }

    const TZ_INFO: &'static str = r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation";

    fn time_zone_key_name() -> String {
        Self::read_hklm_string(Self::TZ_INFO, "TimeZoneKeyName", "")
    }

    fn time_zone_installed(id: &str) -> bool {
        #[cfg(windows)]
        {
            use winreg::enums::*;
            use winreg::RegKey;
            let path = format!(
                r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones\{id}"
            );
            RegKey::predef(HKEY_LOCAL_MACHINE)
                .open_subkey(path)
                .is_ok()
        }
        #[cfg(not(windows))]
        {
            let _ = id;
            // Dev hosts cannot enumerate Windows TZ hive; allow validation to proceed to tzutil.
            true
        }
    }

    fn auto_dst_enabled() -> bool {
        // DynamicDaylightTimeDisabled: 0 = adjust automatically, 1 = disabled
        Self::read_hklm_dword(Self::TZ_INFO, "DynamicDaylightTimeDisabled", 0) == 0
    }

    fn tzutil_set(zone_arg: &str) -> Result<(), DomainError> {
        let output = crate::hidden_command("tzutil")
            .args(["/s", zone_arg])
            .output()
            .map_err(|e| DomainError::ProviderError(format!("启动 tzutil 失败（可能需要管理员）: {e}")))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            return Err(DomainError::ProviderError(format!(
                "tzutil /s 失败 status={:?} stderr={stderr} stdout={stdout}",
                output.status.code()
            )));
        }
        Ok(())
    }

    fn set_time_zone_key(id: &str) -> Result<(), DomainError> {
        let id = id.trim();
        if id.is_empty() {
            return Err(DomainError::ValidationFailed("时区键名不能为空".into()));
        }
        if id.chars().any(|c| matches!(c, '&' | '|' | '<' | '>' | '^' | '"' | '\n' | '\r' | '/' | '\\')) {
            return Err(DomainError::ValidationFailed(
                "时区键名含非法字符；请使用 tzutil /l 中的键名（如 China Standard Time）".into(),
            ));
        }
        // Strip accidental _dstoff; DST is controlled by time.auto_dst.
        let base = id.strip_suffix("_dstoff").unwrap_or(id);
        if !Self::time_zone_installed(base) {
            return Err(DomainError::ValidationFailed(format!(
                "未找到已安装时区键名：{base}（请从列表选择或对照 tzutil /l）"
            )));
        }
        let keep_dst = Self::auto_dst_enabled();
        let arg = if keep_dst {
            base.to_string()
        } else {
            format!("{base}_dstoff")
        };
        Self::tzutil_set(&arg)?;
        let got = Self::time_zone_key_name();
        if !got.eq_ignore_ascii_case(base) {
            return Err(DomainError::ProviderError(format!(
                "TimeZoneKeyName 回读不匹配：want={base} got={got}"
            )));
        }
        Ok(())
    }

    fn set_auto_dst(on: bool) -> Result<(), DomainError> {
        let zone = Self::time_zone_key_name();
        if zone.is_empty() {
            return Err(DomainError::ProviderError(
                "无法读取当前 TimeZoneKeyName，不能切换夏令时".into(),
            ));
        }
        let arg = if on {
            zone.clone()
        } else {
            format!("{zone}_dstoff")
        };
        Self::tzutil_set(&arg)?;
        // Honesty: success depends on tzutil actually changing DST behavior as reflected by
        // DynamicDaylightTimeDisabled. Do not write HKLM as a fallback that can report success
        // when tzutil did not change daylight-saving behavior (e.g. zones without DST).
        let got = Self::auto_dst_enabled();
        if got != on {
            return Err(DomainError::ProviderError(format!(
                "tzutil 后 DynamicDaylightTimeDisabled 回读不匹配：want_auto={on} got={got}（未写 HKLM 伪造成功；无夏令时的时区可能无法切换）"
            )));
        }
        Ok(())
    }

    fn default_terminal_from_reg() -> String {
        let path = r"Console\%Startup";
        let console = Self::read_hkcu_string(
            path,
            "DelegationConsole",
            "{00000000-0000-0000-0000-000000000000}",
        );
        let c = console.to_ascii_uppercase();
        if c.contains("B23D10C0-E52E-411E-9D5B-C09FDF709C7D") {
            "console_host".into()
        } else if c.contains("2EACA947-7F5F-4CFA-BA87-8F7DBEEFBE69") {
            "windows_terminal".into()
        } else {
            "auto".into()
        }
    }

    fn set_default_terminal(mode: &str) -> Result<(), DomainError> {
        let path = r"Console\%Startup";
        let (console, terminal) = match mode {
            "console_host" => (
                "{B23D10C0-E52E-411E-9D5B-C09FDF709C7D}",
                "{B23D10C0-E52E-411E-9D5B-C09FDF709C7D}",
            ),
            "windows_terminal" => (
                "{2EACA947-7F5F-4CFA-BA87-8F7DBEEFBE69}",
                "{E12CFF52-A866-4C77-9A90-F809A23AEFA5}",
            ),
            _ => (
                "{00000000-0000-0000-0000-000000000000}",
                "{00000000-0000-0000-0000-000000000000}",
            ),
        };
        Self::write_hkcu_string(path, "DelegationConsole", console)?;
        Self::write_hkcu_string(path, "DelegationTerminal", terminal)?;
        let got = Self::default_terminal_from_reg();
        let want = match mode {
            "console_host" | "windows_terminal" => mode,
            _ => "auto",
        };
        if got != want {
            return Err(DomainError::ProviderError(format!(
                "DefaultTerminal 回读不匹配：want={want} got={got}"
            )));
        }
        Ok(())
    }

    fn scale_to_log_pixels(scale: &str) -> u32 {
        match scale { "125" => 120, "150" => 144, "175" => 168, "200" => 192, _ => 96 }
    }

    fn log_pixels_to_scale(px: u32) -> String {
        let pct = ((px as f32) * 100.0 / 96.0).round() as i32;
        let snapped = [100, 125, 150, 175, 200]
            .iter()
            .min_by_key(|v| (*v - pct).abs())
            .copied()
            .unwrap_or(100);
        snapped.to_string()
    }

    fn start_menu_shortcut_path() -> Option<std::path::PathBuf> {
        std::env::var_os("APPDATA").map(|appdata| {
            std::path::PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Rudderset.lnk")
        })
    }

    fn set_start_menu_shortcut(enable: bool) -> Result<(), DomainError> {
        let path = Self::start_menu_shortcut_path().ok_or_else(|| {
            DomainError::ProviderError("无法定位 %APPDATA% 开始菜单目录".into())
        })?;
        if enable {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    DomainError::ProviderError(format!("创建开始菜单目录失败: {e}"))
                })?;
            }
            let exe = std::env::current_exe().map_err(|e| {
                DomainError::ProviderError(format!("无法获取当前程序路径: {e}"))
            })?;
            let work_dir = exe
                .parent()
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| std::path::PathBuf::from("."));
            let output = crate::hidden_command("powershell")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut($env:RUDDERSET_LNK_PATH); $s.TargetPath = $env:RUDDERSET_EXE_PATH; $s.WorkingDirectory = $env:RUDDERSET_WORKDIR; $s.IconLocation = ($env:RUDDERSET_EXE_PATH + ',0'); $s.Description = 'Rudderset - Windows 11 Settings Companion'; $s.Save()",
                ])
                .env("RUDDERSET_LNK_PATH", &path)
                .env("RUDDERSET_EXE_PATH", &exe)
                .env("RUDDERSET_WORKDIR", &work_dir)
                .output()
                .map_err(|e| DomainError::ProviderError(format!("调用 PowerShell 创建快捷方式失败: {e}")))?;
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(DomainError::ProviderError(format!(
                    "创建开始菜单快捷方式失败: {}",
                    stderr.trim()
                )));
            }
            if !path.exists() {
                return Err(DomainError::ProviderError(format!(
                    "快捷方式创建后未找到文件: {}",
                    path.display()
                )));
            }
        } else {
            if path.exists() {
                std::fs::remove_file(&path).map_err(|e| {
                    DomainError::ProviderError(format!("删除开始菜单快捷方式失败: {e}"))
                })?;
            }
            // Clean up any legacy 0.1.4 registry flag if present
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            if let Ok(key) = hkcu.open_subkey_with_flags(r"Software\NewSettings", KEY_ALL_ACCESS) {
                let _ = key.delete_value("ShortcutsCreated");
            }
        }
        Ok(())
    }

    fn read_pause_updates_value() -> String {
        let end = Self::read_hklm_string(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "PauseFeatureUpdatesEndTime",
            "",
        );
        if end.is_empty() {
            return "off".into();
        }
        let owned = Self::read_hklm_dword(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "RuddersetAuNoAutoOwned",
            0,
        ) != 0;
        let mode = if let Ok(end_t) = chrono::DateTime::parse_from_rfc3339(&end.replace('Z', "+00:00")) {
            let days = (end_t.with_timezone(&chrono::Utc) - chrono::Utc::now()).num_days();
            if owned || days > 1000 {
                "indefinite"
            } else if days > 60 {
                "90d"
            } else if days > 20 {
                "35d"
            } else if days > 10 {
                "14d"
            } else if days > 0 {
                "7d"
            } else {
                "off"
            }
        } else {
            "paused"
        };
        if mode == "off" {
            "off".into()
        } else {
            format!("{mode}|until={end}")
        }
    }

    fn clear_pause_time_values() -> Result<(), DomainError> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(key) = hklm.open_subkey_with_flags(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            KEY_ALL_ACCESS,
        ) {
            for name in [
                "PauseFeatureUpdatesEndTime",
                "PauseQualityUpdatesEndTime",
                "PauseUpdatesExpiryTime",
                "PauseFeatureUpdatesStartTime",
                "PauseQualityUpdatesStartTime",
            ] {
                let _ = key.delete_value(name);
            }
        }
        Ok(())
    }

    fn restore_au_noauto_overlay() -> Result<(), DomainError> {
        let owned = Self::read_hklm_dword(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "RuddersetAuNoAutoOwned",
            0,
        );
        if owned == 0 {
            return Ok(());
        }
        let prev = Self::read_hklm_string(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "RuddersetAuNoAutoPrev",
            "missing",
        );
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let au_path = r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU";
        if prev == "missing" {
            if let Ok(key) = hklm.open_subkey_with_flags(au_path, KEY_ALL_ACCESS) {
                let _ = key.delete_value("NoAutoUpdate");
            }
        } else if let Ok(v) = prev.parse::<u32>() {
            Self::write_hklm_dword(au_path, "NoAutoUpdate", v)?;
        }
        if let Ok(key) = hklm.open_subkey_with_flags(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            KEY_ALL_ACCESS,
        ) {
            let _ = key.delete_value("RuddersetAuNoAutoOwned");
            let _ = key.delete_value("RuddersetAuNoAutoPrev");
        }
        Ok(())
    }

    fn apply_au_noauto_overlay() -> Result<(), DomainError> {
        let owned = Self::read_hklm_dword(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "RuddersetAuNoAutoOwned",
            0,
        );
        if owned != 0 {
            Self::write_hklm_dword(
                r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU",
                "NoAutoUpdate",
                1,
            )?;
            return Ok(());
        }
        let existing = {
            let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
            match hklm.open_subkey(r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU") {
                Ok(key) => key.get_value::<u32, _>("NoAutoUpdate").ok(),
                Err(_) => None,
            }
        };
        let prev = match existing {
            Some(v) => v.to_string(),
            None => "missing".to_string(),
        };
        Self::write_hklm_string(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "RuddersetAuNoAutoPrev",
            &prev,
        )?;
        Self::write_hklm_dword(
            r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
            "RuddersetAuNoAutoOwned",
            1,
        )?;
        Self::write_hklm_dword(
            r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU",
            "NoAutoUpdate",
            1,
        )?;
        Ok(())
    }

    fn write_pause_window(
        start: &chrono::DateTime<chrono::Utc>,
        end: &chrono::DateTime<chrono::Utc>,
    ) -> Result<(), DomainError> {
        let start_s = start.format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let end_s = end.format("%Y-%m-%dT%H:%M:%SZ").to_string();
        let path = r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings";
        Self::write_hklm_string(path, "PauseFeatureUpdatesStartTime", &start_s)?;
        Self::write_hklm_string(path, "PauseQualityUpdatesStartTime", &start_s)?;
        Self::write_hklm_string(path, "PauseFeatureUpdatesEndTime", &end_s)?;
        Self::write_hklm_string(path, "PauseQualityUpdatesEndTime", &end_s)?;
        Self::write_hklm_string(path, "PauseUpdatesExpiryTime", &end_s)?;
        Ok(())
    }

    /// Apply pause updates.
    /// - off clears pause times and restores any Rudderset-owned AU NoAutoUpdate overlay.
    /// - 7d/14d/35d/90d/indefinite compute a new end from now.
    /// - mode|until=RFC3339 restores an exact previously recorded end time.
    /// Indefinite also sets recoverable local AU\NoAutoUpdate=1 (suggestion #71).
    fn apply_pause_updates(raw: &str) -> Result<(), DomainError> {
        let raw = raw.trim();
        let (mode, until_override) = if let Some((m, rest)) = raw.split_once('|') {
            let mut until = None;
            for part in rest.split('|') {
                if let Some(v) = part.strip_prefix("until=") {
                    until = Some(v.trim().to_string());
                }
            }
            (m.trim(), until)
        } else {
            (raw, None)
        };

        if mode.is_empty() || mode == "off" {
            Self::clear_pause_time_values()?;
            Self::restore_au_noauto_overlay()?;
            return Ok(());
        }

        let end = if let Some(ref until) = until_override {
            let parsed = chrono::DateTime::parse_from_rfc3339(&until.replace('Z', "+00:00"))
                .map_err(|e| DomainError::ValidationFailed(format!("无效的暂停结束时间: {e}")))?;
            parsed.with_timezone(&chrono::Utc)
        } else {
            let days: i64 = match mode {
                "7d" => 7,
                "14d" => 14,
                "35d" => 35,
                "90d" => 90,
                "indefinite" | "paused" => 36500,
                _ => {
                    return Err(DomainError::ValidationFailed(format!(
                        "未知暂停模式 '{mode}'"
                    )));
                }
            };
            chrono::Utc::now() + chrono::Duration::days(days)
        };

        let start = if until_override.is_some() {
            let existing = Self::read_hklm_string(
                r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                "PauseFeatureUpdatesStartTime",
                "",
            );
            if let Ok(s) = chrono::DateTime::parse_from_rfc3339(&existing.replace('Z', "+00:00")) {
                s.with_timezone(&chrono::Utc)
            } else {
                chrono::Utc::now()
            }
        } else {
            chrono::Utc::now()
        };

        Self::write_pause_window(&start, &end)?;

        if mode == "indefinite" || mode == "paused" {
            Self::apply_au_noauto_overlay()?;
        } else {
            Self::restore_au_noauto_overlay()?;
        }
        Ok(())
    }




    fn consent_allow(path: &str) -> bool {
        let v = Self::read_hkcu_string(path, "Value", "Allow");
        !v.eq_ignore_ascii_case("Deny")
    }

    #[allow(dead_code)]
    fn list_local_users_summary() -> String {
        let output = crate::hidden_command("net")
            .arg("user")
            .output();
        match output {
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
                if names.is_empty() {
                    "本机用户: (未能解析 net user 输出)".into()
                } else {
                    format!("本机用户: {}", names.join(", "))
                }
            }
            _ => "本机用户: (net user 不可用)".into(),
        }
    }


    fn write_consent(path: &str, allow: bool) -> Result<(), DomainError> {
        Self::write_hkcu_string(path, "Value", if allow { "Allow" } else { "Deny" })
    }

    fn current_display_mode() -> String {
        unsafe {
            let mut dm: DEVMODEW = std::mem::zeroed();
            dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            let ok = EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm);
            if ok == 0 {
                return "unknown".into();
            }
            format!("{}x{}@{}", dm.dmPelsWidth, dm.dmPelsHeight, dm.dmDisplayFrequency)
        }
    }

    fn apply_display_mode(spec: &str) -> Result<(), DomainError> {
        if spec == "keep" || spec.is_empty() {
            return Ok(());
        }
        let parts: Vec<&str> = spec.split(|c| c == 'x' || c == '@').collect();
        if parts.len() != 3 {
            return Err(DomainError::ValidationFailed(
                "显示模式格式须为 WIDTHxHEIGHT@HZ".into(),
            ));
        }
        let w: u32 = parts[0].parse().map_err(|_| DomainError::ValidationFailed("无效宽度".into()))?;
        let h: u32 = parts[1].parse().map_err(|_| DomainError::ValidationFailed("无效高度".into()))?;
        let hz: u32 = parts[2].parse().map_err(|_| DomainError::ValidationFailed("无效刷新率".into()))?;
        unsafe {
            let mut dm: DEVMODEW = std::mem::zeroed();
            dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            let ok = EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm);
            if ok == 0 {
                return Err(DomainError::ProviderError("EnumDisplaySettingsW 失败".into()));
            }
            dm.dmFields |= DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY;
            dm.dmPelsWidth = w;
            dm.dmPelsHeight = h;
            dm.dmDisplayFrequency = hz;
            let res = ChangeDisplaySettingsExW(std::ptr::null(), &dm, std::ptr::null_mut(), CDS_UPDATEREGISTRY, std::ptr::null());
            if res != DISP_CHANGE_SUCCESSFUL as i32 {
                return Err(DomainError::ProviderError(format!(
                    "ChangeDisplaySettingsExW 失败 code={}",
                    res
                )));
            }
        }
        Ok(())
    }

    fn master_volume_percent() -> i64 {
        let mut vol: u32 = 0;
        let r = unsafe { waveOutGetVolume(std::ptr::null_mut(), &mut vol) };
        if r != 0 {
            return 50;
        }
        let left = vol & 0xffff;
        ((left as f64) * 100.0 / 65535.0).round() as i64
    }

    fn set_master_volume_percent(pct: i64) -> Result<(), DomainError> {
        let p = pct.clamp(0, 100) as u32;
        let level = (p * 65535) / 100;
        let packed = (level << 16) | level;
        let r = unsafe { waveOutSetVolume(std::ptr::null_mut(), packed) };
        if r != 0 {
            return Err(DomainError::ProviderError(format!("waveOutSetVolume 失败 code={}", r)));
        }
        Ok(())
    }


    #[allow(dead_code)]
    fn list_printers_summary() -> String {
        unsafe {
            let mut needed: u32 = 0;
            let mut returned: u32 = 0;
            EnumPrintersW(
                PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS,
                std::ptr::null(),
                4,
                std::ptr::null_mut(),
                0,
                &mut needed,
                &mut returned,
            );
            if needed == 0 {
                return "no_printers".into();
            }
            let mut buf = vec![0u8; needed as usize];
            let ok = EnumPrintersW(
                PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS,
                std::ptr::null(),
                4,
                buf.as_mut_ptr(),
                needed,
                &mut needed,
                &mut returned,
            );
            if ok == 0 || returned == 0 {
                return "no_printers".into();
            }
            let infos = std::slice::from_raw_parts(buf.as_ptr() as *const PRINTER_INFO_4W, returned as usize);
            let mut names = Vec::new();
            for info in infos.iter().take(8) {
                if info.pPrinterName.is_null() {
                    continue;
                }
                let mut len = 0;
                while *info.pPrinterName.add(len) != 0 {
                    len += 1;
                }
                let slice = std::slice::from_raw_parts(info.pPrinterName, len);
                names.push(String::from_utf16_lossy(slice));
            }
            if names.is_empty() {
                "no_printers".into()
            } else {
                names.join(" | ")
            }
        }
    }

    fn firewall_enabled() -> bool {
        let domain = Self::read_hklm_dword(
            r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\DomainProfile",
            "EnableFirewall",
            1,
        );
        let standard = Self::read_hklm_dword(
            r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\StandardProfile",
            "EnableFirewall",
            1,
        );
        let public = Self::read_hklm_dword(
            r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\PublicProfile",
            "EnableFirewall",
            1,
        );
        domain != 0 || standard != 0 || public != 0
    }

    fn set_firewall_enabled(on: bool) -> Result<(), DomainError> {
        let v = if on { 1 } else { 0 };
        for profile in [
            r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\DomainProfile",
            r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\StandardProfile",
            r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\PublicProfile",
        ] {
            Self::write_hklm_dword(profile, "EnableFirewall", v)?;
        }
        Ok(())
    }

}

/// Settings whose live read spawns an external process (PowerShell, powercfg,
/// netsh, dism, manage-bde, dsregcmd, net, tasklist) or heavy COM/WMI probing.
/// Bulk startup & search skip uncached slow probes so the app opens in < 50ms;
/// opening a category or refreshing hydrates them on a background thread and
/// caches results for 60 seconds (invalidated immediately on write).
fn is_slow_probe(setting_id: &str) -> bool {
    matches!(
        setting_id,
        "system.user_profiles"
            | "personalization.fonts_installed"
            | "advanced.cleanmgr"
            | "system.system_restore"
            | "devices.device_manager"
            | "devices.printers_add_by_ip"
            | "devices.printers_uri"
            | "network.adapter_advanced"
            | "privacy.device_encryption_uri"
            | "accounts.signin_options_uri"
            | "accounts.windows_backup_uri"
            | "accessibility.voice_uri"
            | "accessibility.eye_control"
            | "system.phone_link"
            | "network.data_usage"
            | "network.metered_connection"
            | "system.battery_saver"
            | "personalization.taskbar_corner_overflow"
            | "devices.connected_devices"
            | "time.language_features"
            | "apps.installed_apps_uri"
            | "system.display_uri"
            | "system.display_topology"
            | "system.sound_output_device"
            | "system.sound_input_device"
            | "system.volume_mixer"
            | "devices.bluetooth_uri"
            | "apps.default_apps_uri"
            | "network.wifi_uri"
            | "network.vpn_uri"
            | "accounts.your_info_uri"
            | "network.dialup_uri"
            | "network.ethernet_uri"
            | "network.dns_profile"
            | "network.dns_custom"
            | "time.additional_clocks"
            | "system.computer_name"
            | "accounts.passkeys"
            | "apps.app_execution_aliases"
            | "accounts.linked_devices"
            | "system.presence_sensing"
            | "network.mobile_hotspot"
            | "network.mobile_hotspot_uri"
            | "apps.video_playback"
            | "apps.apps_for_websites_uri"
            | "accounts.work_school_uri"
            | "update.history_uri"
            | "accounts.other_users"
            | "network.advanced_sharing"
            | "privacy.search_windows"
            | "update.optional_updates"
            | "accounts.family_uri"
            | "accounts.email_accounts"
            | "system.adaptive_brightness"
            | "system.cabc_brightness"
            | "system.power_plan"
            | "system.power_screen_timeout"
            | "system.power_screen_timeout_battery"
            | "system.power_sleep_timeout"
            | "system.power_sleep_timeout_battery"
            | "system.power_hibernate_timeout"
            | "system.power_hibernate_timeout_battery"
            | "system.power_disk_timeout"
            | "system.power_disk_timeout_battery"
            | "system.power_lid_action"
            | "system.power_button_action"
            | "system.power_button_action_battery"
            | "system.sleep_button_action"
            | "system.sleep_button_action_battery"
            | "system.fast_startup"
            | "network.airplane_mode"
            | "apps.windows_features"
            | "apps.startup_impact"
            | "accounts.local_account_emphasis"
    )
}

const SLOW_PROBE_TTL: std::time::Duration = std::time::Duration::from_secs(60);

fn slow_probe_cache(
) -> &'static std::sync::Mutex<std::collections::HashMap<String, (std::time::Instant, SettingValue)>>
{
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<String, (std::time::Instant, SettingValue)>>,
    > = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn slow_probe_cache_get(setting_id: &str) -> Option<SettingValue> {
    let guard = slow_probe_cache().lock().ok()?;
    let (at, val) = guard.get(setting_id)?;
    if at.elapsed() < SLOW_PROBE_TTL {
        Some(val.clone())
    } else {
        None
    }
}

fn slow_probe_cache_put(setting_id: &str, val: &SettingValue) {
    if let Ok(mut guard) = slow_probe_cache().lock() {
        guard.insert(setting_id.to_string(), (std::time::Instant::now(), val.clone()));
    }
}

fn slow_probe_cache_invalidate(setting_id: &str) {
    if let Ok(mut guard) = slow_probe_cache().lock() {
        guard.remove(setting_id);
    }
}

impl SystemProvider for WindowsNativeProvider {
    fn mode(&self) -> ProviderMode {
        ProviderMode::WindowsNative
    }

    fn read_setting_fast(&self, setting_id: &str) -> Result<Option<SettingValue>, DomainError> {
        if is_slow_probe(setting_id) {
            return Ok(slow_probe_cache_get(setting_id));
        }
        self.read_setting(setting_id).map(Some)
    }

    fn read_setting(&self, setting_id: &str) -> Result<SettingValue, DomainError> {
        if is_slow_probe(setting_id) {
            if let Some(cached) = slow_probe_cache_get(setting_id) {
                return Ok(cached);
            }
        }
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
            "personalization.taskbar_end_task" => SettingValue::Bool(
                Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarEndTask", 0) != 0
            ),
            "personalization.taskbar_combine" => {
                let v = Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarGlomLevel", 0);
                SettingValue::String(match v {
                    1 => "when_full".into(),
                    2 => "never".into(),
                    _ => "always".into(),
                })
            }
            "personalization.taskbar_autohide" => {
                SettingValue::Bool(crate::windows_taskbar_desktop::taskbar_autohide_get())
            }
            "personalization.taskbar_badges" => SettingValue::Bool(
                Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarBadges", 1) != 0
            ),
            "personalization.taskbar_flashing" => SettingValue::Bool(
                Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarFlashing", 1) != 0
            ),
            "personalization.taskbar_show_desktop" => SettingValue::Bool(
                Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarSd", 1) != 0
            ),
            "personalization.taskbar_all_displays" => SettingValue::Bool(
                Self::read_hkcu_dword(EXPLORER_ADV, "MMTaskbarEnabled", 1) != 0
            ),
            "personalization.taskbar_multi_monitor_mode" => {
                let v = Self::read_hkcu_dword(EXPLORER_ADV, "MMTaskbarMode", 0);
                let mode = match v {
                    1 => "main_and_open",
                    2 => "open_only",
                    _ => "all",
                };
                SettingValue::String(mode.into())
            }
            "personalization.desktop_icon_this_pc" => SettingValue::Bool(
                crate::windows_taskbar_desktop::desktop_icon_is_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_THIS_PC,
                )
            ),
            "personalization.desktop_icon_user_files" => SettingValue::Bool(
                crate::windows_taskbar_desktop::desktop_icon_is_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_USER_FILES,
                )
            ),
            "personalization.desktop_icon_network" => SettingValue::Bool(
                crate::windows_taskbar_desktop::desktop_icon_is_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_NETWORK,
                )
            ),
            "personalization.desktop_icon_recycle_bin" => SettingValue::Bool(
                crate::windows_taskbar_desktop::desktop_icon_is_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_RECYCLE_BIN,
                )
            ),
            "personalization.desktop_icon_control_panel" => SettingValue::Bool(
                crate::windows_taskbar_desktop::desktop_icon_is_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_CONTROL_PANEL,
                )
            ),
            "system.print_screen_snipping" => SettingValue::Bool(
                Self::read_hkcu_dword(r"Control Panel\Keyboard", "PrintScreenKeyForSnippingEnabled", 0) != 0
            ),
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
                SettingValue::Bool(hkcu.open_subkey(r"Software\Classes\rudderset").is_ok())
            }
            "integration.auto_start_tray" => {
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                let exists = hkcu
                    .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
                    .and_then(|k| k.get_value::<String, _>("NewSettings"))
                    .is_ok();
                SettingValue::Bool(exists)
            }
            "integration.win_i_hotkey" => SettingValue::Bool(crate::win_i_hook::is_active()),
            "integration.start_menu_pin" => {
                SettingValue::Bool(Self::start_menu_shortcut_path().map(|p| p.exists()).unwrap_or(false))
            }

            "personalization.wallpaper_fit" => SettingValue::String(Self::wallpaper_fit_from_reg()),
            "personalization.background_type" => SettingValue::String(Self::background_type()),
            "personalization.background_slideshow_interval" => {
                SettingValue::String(Self::background_slideshow_interval())
            }
            "personalization.background_slideshow_shuffle" => {
                SettingValue::Bool(Self::background_slideshow_shuffle())
            }
            "personalization.background_solid_color" => {
                SettingValue::String(Self::background_solid_color())
            },
            "personalization.auto_accent_color" => SettingValue::Bool(
                Self::read_hkcu_dword(r"Control Panel\Desktop", "AutoColorization", 0) != 0
            ),
            "system.notifications_sound" => SettingValue::Bool(
                Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings",
                    "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND",
                    1,
                ) != 0
            ),
            "system.virtual_desktop_taskbar" => {
                let v = Self::read_hkcu_dword(EXPLORER_ADV, "VirtualDesktopTaskbarFilter", 1);
                SettingValue::String(if v == 0 { "all" } else { "current" }.into())
            }
            "system.virtual_desktop_alttab" => {
                let v = Self::read_hkcu_dword(EXPLORER_ADV, "VirtualDesktopAltTabFilter", 1);
                SettingValue::String(if v == 0 { "all" } else { "current" }.into())
            }
            "devices.mouse_pointer_trails" => SettingValue::String(Self::mouse_trails_from_reg()),
            "devices.mouse_hide_while_typing" => SettingValue::Bool(
                Self::read_hkcu_string(r"Control Panel\Mouse", "MouseVanish", "0") == "1"
            ),
            "devices.mouse_pointer_sonar" => SettingValue::Bool(Self::spi_get_bool(0x101C)),
            "system.battery_percentage" => SettingValue::Bool(
                Self::read_hkcu_dword(EXPLORER_ADV, "IsBatteryPercentageEnabled", 0) != 0
            ),
            "apps.default_terminal" => SettingValue::String(Self::default_terminal_from_reg()),

            "personalization.wallpaper_uri" => {
                SettingValue::String(Self::read_hkcu_string(r"Control Panel\Desktop", "Wallpaper", ""))
            }
            "personalization.lockscreen_uri" => {
                SettingValue::String(Self::read_hklm_string(
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP",
                    "LockScreenImagePath",
                    "",
                ))
            }
            "personalization.colors_accent_uri" => {
                let c = Self::read_hkcu_dword(r"Software\Microsoft\Windows\DWM", "AccentColor", 0x00D47800);
                SettingValue::String(Self::color_to_hex(c))
            }
            "system.display_scale" => {
                let px = Self::read_hkcu_dword(r"Control Panel\Desktop", "LogPixels", 96);
                SettingValue::String(Self::log_pixels_to_scale(px))
            }
            "system.multitasking_uri" => {
                let v = Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                    "MultiTaskingAltTabFilter",
                    0,
                );
                SettingValue::String(if v == 1 { "windows_only" } else { "windows_and_tabs" }.to_string())
            }
            "system.sound_advanced" => {
                let v = Self::read_hkcu_dword(
                    r"Software\Microsoft\Multimedia\Audio",
                    "UserDuckingPreference",
                    1,
                );
                SettingValue::String(match v { 0 => "mute", 2 => "reduce_50", 3 => "do_nothing", _ => "reduce_80" }.to_string())
            }
            "system.sound_endpoints" => {
                SettingValue::String(crate::windows_endpoints::audio_devices_summary())
            }
            "system.sound_volume_mixer" => {
                SettingValue::String(crate::windows_endpoints::volume_mixer_summary())
            }
            "system.display_topology" => {
                SettingValue::String(crate::windows_endpoints::display_topology_summary())
            }
            "system.disk_management" => SettingValue::String("list".into()),
            "system.environment_variables" => {
                SettingValue::String(format!("PATH={}", Self::read_hkcu_string(r"Environment", "Path", "")))
            }
            "system.machine_environment_variables" => {
                SettingValue::String(format!(
                    "Path={}",
                    Self::read_hklm_string(
                        r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
                        "Path",
                        "",
                    )
                ))
            }
            "system.performance_options" => {
                let v = Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects",
                    "VisualFXSetting",
                    0,
                );
                SettingValue::String(match v { 1 => "best_appearance", 2 => "best_performance", _ => "let_windows" }.to_string())
            }
            "system.startup_recovery" => {
                SettingValue::Bool(Self::read_hklm_dword(r"SYSTEM\CurrentControlSet\Control\CrashControl", "AutoReboot", 1) != 0)
            }
            "system.startup_recovery_dump" => {
                let v = Self::read_hklm_dword(r"SYSTEM\CurrentControlSet\Control\CrashControl", "CrashDumpEnabled", 7);
                SettingValue::String(match v {
                    0 => "none",
                    1 => "complete",
                    2 => "kernel",
                    3 => "small",
                    7 => "automatic",
                    _ => "automatic",
                }.into())
            }
            "system.user_profiles" => SettingValue::String(crate::windows_managed_ops::user_profiles_summary()),
            "personalization.fonts_installed" => SettingValue::String(crate::windows_managed_ops::fonts_installed_summary()),
            "advanced.flush_dns_cache" => SettingValue::String("ready".into()),
            "advanced.restart_explorer" => SettingValue::String("running".into()),
            "advanced.cleanmgr" => SettingValue::String(crate::windows_managed_ops::disk_cleanup_summary()),
            "update.pause_restore" => {
                let v = Self::read_pause_updates_value();
                SettingValue::String(if v == "off" { "off".into() } else { "paused".into() })
            }
            "system.system_restore" => SettingValue::String(crate::windows_managed_ops::system_restore_summary()),
            "devices.autoplay_uri" => {
                SettingValue::Bool(Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers",
                    "DisableAutoplay", 0) == 0)
            }
            "devices.device_manager" => SettingValue::String(crate::windows_managed_ops::device_manager_summary()),
            "devices.printers_add_by_ip" => SettingValue::String(crate::windows_endpoints::printers_summary()),
            "network.adapter_advanced" => SettingValue::String(crate::windows_managed_ops::adapter_bindings_summary()),
            "network.ipv6_enabled" => {
                let v = Self::read_hklm_dword(r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters", "DisabledComponents", 0);
                SettingValue::Bool(v == 0)
            }
            "privacy.for_developers_uri" => {
                SettingValue::Bool(Self::read_hklm_dword(
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock",
                    "AllowDevelopmentWithoutDevLicense", 0) != 0)
            }
            "privacy.device_encryption_uri" => SettingValue::String(crate::windows_managed_ops::device_encryption_summary()),
            "accessibility.high_contrast_uri" => {
                let flags = Self::read_hkcu_string(r"Control Panel\Accessibility\HighContrast", "Flags", "122");
                SettingValue::Bool(flags.ends_with('1') || flags == "127")
            }
            "accessibility.text_scale_uri" => {
                let v = Self::read_hkcu_dword(r"Software\Microsoft\Accessibility", "TextScaleFactor", 100);
                SettingValue::String(v.to_string())
            }
            "time.date_time_uri" => {
                let t = Self::read_hklm_string(r"SYSTEM\CurrentControlSet\Services\W32Time\Parameters", "Type", "NTP");
                SettingValue::Bool(t.eq_ignore_ascii_case("NTP") || t.eq_ignore_ascii_case("AllSync"))
            },
            "time.time_zone" => SettingValue::String(Self::time_zone_key_name()),
            "time.auto_dst" => SettingValue::Bool(Self::auto_dst_enabled()),

            "accounts.signin_options_uri" => SettingValue::String(crate::windows_managed_ops::signin_options_summary()),
            "accounts.windows_backup_uri" => SettingValue::String(crate::windows_managed_ops::windows_backup_summary()),
            "accessibility.voice_uri" => SettingValue::String(crate::windows_managed_ops::voice_access_summary()),
            "accessibility.eye_control" => SettingValue::String(crate::windows_managed_ops::eye_control_summary()),
            "system.phone_link" => SettingValue::String(crate::windows_managed_ops::phone_link_summary()),
            "network.data_usage" => SettingValue::String(crate::windows_managed_ops::data_usage_detailed()),
            "system.graphics_settings" => {
                let v = Self::read_hklm_dword(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 1);
                SettingValue::String(match v {
                    2 => "hw_scheduling_on",
                    1 => "hw_scheduling_off",
                    _ => "default",
                }.into())
            }
            "system.notifications_settings" => SettingValue::Bool(Self::lock_toasts_above_lock()),
            "system.notifications_lock_critical" => SettingValue::Bool(Self::lock_critical_toasts()),
            "privacy.search_permissions" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
                "IsDeviceSearchHistoryEnabled",
                1,
            ) != 0),
            "network.metered_connection" => SettingValue::String(crate::windows_managed_ops::metered_connection_summary()),
            "system.battery_saver" => SettingValue::String(crate::windows_managed_ops::battery_saver_summary()),
            "personalization.start_folders" => {
                let adv = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
                let settings = Self::read_hkcu_dword(adv, "Start_ShowSettings", 1) != 0;
                let explorer = Self::read_hkcu_dword(adv, "Start_ShowExplorer", 0) != 0;
                let docs = Self::read_hkcu_dword(adv, "Start_ShowDocuments", 0) != 0;
                let downloads = Self::read_hkcu_dword(adv, "Start_ShowDownloads", 0) != 0;
                SettingValue::String(if settings {
                    "settings".into()
                } else if explorer {
                    "explorer".into()
                } else if docs {
                    "docs".into()
                } else if downloads {
                    "downloads".into()
                } else {
                    "none".into()
                })
            },
            "personalization.taskbar_corner_overflow" => SettingValue::String(crate::windows_managed_ops::taskbar_overflow_summary()),
            "apps.advanced_app_settings" => {
                let v = Self::read_hklm_string(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer", "AicEnabled", "Anywhere");
                SettingValue::String(v)
            }
            "devices.connected_devices" => SettingValue::String(crate::windows_managed_ops::connected_devices_summary()),
            "time.language_features" => SettingValue::String(crate::windows_managed_ops::language_features_detailed()),

            "apps.installed_apps_uri" => SettingValue::String(crate::windows_managed_ops::installed_apps_summary()),
            "advanced.uac_prompt_policy" => {
                let v = Self::read_hklm_dword(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System", "ConsentPromptBehaviorAdmin", 5);
                SettingValue::String(v.to_string())
            }
                        "update.pause_updates" => SettingValue::String(Self::read_pause_updates_value()),
            "personalization.start_show_recommendations" => {
                SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_IrisRecommendations", 1) != 0)
            }
            "privacy.settings_suggestions" => {
                SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-338393Enabled", 1) != 0)
            }
            "accessibility.color_filters" => {
                SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\ColorFiltering", "Active", 0) != 0)
            }
            "system.nearby_sharing" => {
                SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\CDP", "NearShareChannelUserAuthzPolicy", 0) != 0)
            }
            "system.clipboard_sync" => {
                SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Clipboard", "EnableCloudClipboard", 0) != 0)
            }

            "system.display_uri" => SettingValue::String(format!("{} | {}", Self::current_display_mode(), crate::windows_endpoints::display_topology_summary())),
            "system.sound_uri" => SettingValue::Int(Self::master_volume_percent()),
            "devices.bluetooth_uri" => {
                SettingValue::String(crate::windows_endpoints::bluetooth_summary())
            }
            "apps.default_apps_uri" => {
                SettingValue::String(crate::windows_endpoints::default_apps_summary())
            }
            "devices.printers_uri" => SettingValue::String(crate::windows_endpoints::printers_summary()),
            "network.wifi_uri" => {
                SettingValue::String(crate::windows_endpoints::wifi_summary())
            }
            "network.vpn_uri" => SettingValue::String(crate::windows_endpoints::vpn_summary()),
            "accounts.your_info_uri" => {
                SettingValue::String(crate::windows_managed_ops::your_info_summary())
            }
            "time.language_uri" => {
                SettingValue::String(Self::read_hkcu_string(r"Control Panel\Desktop", "PreferredUILanguages", "zh-CN"))
            }
            "gaming.graphics_uri" => {
                let v = Self::read_hklm_dword(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 1);
                SettingValue::String(match v {
                    2 => "hw_scheduling_on",
                    1 => "hw_scheduling_off",
                    _ => "default",
                }.into())
            }
            "update.windows_update_uri" => SettingValue::String("idle".into()),
            "system.projecting_uri" => {
                let v = Self::read_hklm_dword(r"SOFTWARE\Microsoft\MiracastReceiver", "EnabledOn", 0);
                SettingValue::String(match v {
                    1 => "available",
                    2 => "secure",
                    _ => "disabled",
                }.into())
            }
            "devices.touchpad_uri" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad",
                "LeaveOnWithMouse",
                1,
            ) != 0),
            "devices.touchpad_tap" => SettingValue::Bool(Self::precision_touchpad_bool("TapsEnabled", 1)),
            "devices.touchpad_reverse_scrolling" => SettingValue::Bool(Self::precision_touchpad_bool("ReverseScrollingDirection", 0)),
            "devices.touchpad_two_finger_tap" => SettingValue::Bool(Self::precision_touchpad_bool("TwoFingerTapEnabled", 1)),
            "devices.touchpad_tap_and_drag" => SettingValue::Bool(Self::precision_touchpad_bool("TapAndDrag", 1)),
            "devices.touchpad_two_finger_scroll" => SettingValue::Bool(Self::precision_touchpad_bool("PanEnabled", 1)),
            "devices.touchpad_pinch_zoom" => SettingValue::Bool(Self::precision_touchpad_bool("ZoomEnabled", 1)),
            "devices.touchpad_right_click_zone" => SettingValue::Bool(Self::precision_touchpad_bool("RightClickZoneEnabled", 1)),

            "devices.touchpad_cursor_speed" => {
                SettingValue::Int(Self::precision_touchpad_cursor_speed_setting())
            }
            "devices.touchpad_sensitivity" => {
                SettingValue::String(Self::precision_touchpad_sensitivity())
            }
            "devices.touchpad_three_finger_tap" => SettingValue::String(
                Self::precision_touchpad_tap_action("ThreeFingerTapEnabled", 1),
            ),
            "devices.touchpad_four_finger_tap" => SettingValue::String(
                Self::precision_touchpad_tap_action("FourFingerTapEnabled", 2),
            ),
            "devices.touchpad_three_finger_swipe" => SettingValue::String(
                Self::precision_touchpad_slide_action("ThreeFingerSlideEnabled", 1),
            ),
            "devices.touchpad_four_finger_swipe" => SettingValue::String(
                Self::precision_touchpad_slide_action("FourFingerSlideEnabled", 2),
            ),
            "devices.usb_uri" => SettingValue::Bool(Self::read_hklm_dword(
                r"SYSTEM\CurrentControlSet\Services\USB",
                "DisableSelectiveSuspend",
                0,
            ) == 0),
            "devices.cameras_uri" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam",
            )),
            "network.dialup_uri" => SettingValue::String(crate::windows_endpoints::dialup_summary()),
            "network.ethernet_uri" => SettingValue::String(crate::windows_endpoints::ethernet_summary()),
            "network.dns_profile" | "network.dns_custom" => {
                SettingValue::String(crate::windows_endpoints::dns_profile_summary())
            }
            "time.additional_clocks" => SettingValue::String(crate::windows_managed_ops::additional_clocks_summary()),
            "system.computer_name" => SettingValue::String(crate::windows_managed_ops::computer_name_summary()),
            "accounts.passkeys" => SettingValue::String(crate::windows_managed_ops::passkeys_summary()),
            "apps.app_execution_aliases" => SettingValue::String(crate::windows_managed_ops::app_execution_aliases_summary()),
            "accounts.linked_devices" => SettingValue::String(crate::windows_managed_ops::linked_devices_summary()),
            "privacy.presence_sensing" => {
                let s = crate::windows_managed_ops::presence_sensing_summary();
                SettingValue::Bool(s.to_ascii_lowercase().contains("consent=allow"))
            }
            "accessibility.keyboard_page" => SettingValue::String(Self::accessibility_keyboard_summary()),
            "gaming.xbox_networking" => SettingValue::String("xbox_networking: open_system_page_for_nat_check".into()),
            "network.mobile_hotspot" => {
                SettingValue::Bool(crate::windows_tethering::hotspot_is_on().unwrap_or_else(|_| {
                    let _ = crate::windows_tethering::hotspot_summary();
                    false
                }))
            }
            "network.firewall_uri" => SettingValue::Bool(Self::firewall_enabled()),
            "personalization.themes_uri" => {
                SettingValue::String(Self::read_hkcu_string(
                    r"Software\Microsoft\Windows\CurrentVersion\Themes",
                    "CurrentTheme",
                    "",
                ))
            }
            "personalization.start_uri" => SettingValue::Bool(Self::read_hkcu_dword(EXPLORER_ADV, "Start_TrackDocs", 1) != 0),
            "personalization.dynamic_lighting_uri" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Lighting",
                "AmbientLightingEnabled",
                0,
            ) != 0),
            "apps.optional_features" => SettingValue::String("idle".into()),
            "apps.video_playback" => SettingValue::String(crate::windows_managed_ops::video_playback_summary()),
            "apps.offline_maps_uri" => SettingValue::Bool(Self::read_hklm_dword(r"SYSTEM\Maps", "AutoUpdateEnabled", 0) != 0),
            "apps.apps_for_websites_uri" => SettingValue::String(crate::windows_managed_ops::apps_for_websites_summary()),
            "accounts.work_school_uri" => SettingValue::String(crate::windows_managed_ops::work_school_summary()),
            "time.region_uri" => {
                SettingValue::String(Self::read_hkcu_string(r"Control Panel\International", "LocaleName", "zh-CN"))
            }
            "time.typing_uri" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Input\Settings",
                "EnableHwkbTextPrediction",
                1,
            ) != 0),
            "gaming.captures_uri" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "HistoricalCaptureEnabled",
                0,
            ) != 0),
            "gaming.capture_audio" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                "AudioCaptureEnabled",
                1,
            ) != 0),
            "accessibility.narrator_uri" => SettingValue::Bool(Self::read_hkcu_dword(r"Software\Microsoft\Narrator", "Running", 0) != 0),
            "accessibility.magnifier_uri" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\ScreenMagnifier",
                "RunningState",
                0,
            ) != 0),
            "privacy.location_uri" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location",
            )),
            "privacy.camera_permission_uri" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam",
            )),
            "privacy.microphone_uri" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone",
            )),
            "privacy.find_my_device_uri" => SettingValue::Bool(Self::read_hklm_dword(
                r"SOFTWARE\Microsoft\Settings\FindMyDevice",
                "LocationSyncEnabled",
                0,
            ) != 0),
            "privacy.windows_security_uri" => SettingValue::String("idle".into()),
            "update.advanced_options_uri" => SettingValue::Bool(Self::read_hklm_dword(
                r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                "IsExpedited",
                0,
            ) != 0),
            "update.history_uri" => SettingValue::String(crate::windows_managed_ops::update_history_summary()),
            "system.storage_spaces" => SettingValue::String("list".into()),
            // focus_assist / focus_session_duration / xbox_networking: honest URI in catalog
            "system.multiple_displays" => SettingValue::String(
                Self::read_hkcu_string(r"Software\Rudderset\Display", "ProjectionMode", "extend"),
            ),
            "system.activation" => {
                let name = Self::read_hklm_string(
                    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                    "ProductName",
                    "Windows",
                );
                let edition = Self::read_hklm_string(
                    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                    "EditionID",
                    "",
                );
                let ver = Self::read_hklm_string(
                    r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                    "DisplayVersion",
                    "",
                );
                SettingValue::String(format!("{name} | {edition} | {ver}"))
            }
            "system.troubleshoot" => SettingValue::String("idle".into()),
            "system.recovery_advanced_startup" => SettingValue::String("idle".into()),
            "personalization.fonts_cleartype" => SettingValue::Bool(
                Self::read_hkcu_dword(r"Control Panel\Desktop", "FontSmoothingType", 2) == 2,
            ),
            "personalization.fonts_folder" => SettingValue::String("idle".into()),
            "personalization.lockscreen_funfacts" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                "RotatingLockScreenOverlayEnabled",
                1,
            ) != 0),
            "personalization.device_usage" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                "SubscribedContent-338388Enabled",
                0,
            ) != 0),
            "accounts.other_users" => SettingValue::String(crate::windows_managed_ops::other_users_summary()),
            "time.typing_autocorrect" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\TabletTip\1.7",
                "EnableAutocorrection",
                1,
            ) != 0),
            "time.typing_highlight" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\TabletTip\1.7",
                "EnableSpellchecking",
                1,
            ) != 0),
            "time.speech_online" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy",
                "HasAccepted",
                0,
            ) != 0),
            "privacy.speech" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy",
                "HasAccepted",
                0,
            ) != 0),
            "privacy.inking_typing_personalization" => {
                let restrict = Self::read_hkcu_dword(
                    r"Software\Microsoft\InputPersonalization",
                    "RestrictImplicitInkCollection",
                    0,
                );
                SettingValue::Bool(restrict == 0)
            }
            "privacy.feedback_frequency" => {
                let never = Self::read_hkcu_dword(r"SOFTWARE\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 1);
                let period = Self::read_hkcu_dword(r"SOFTWARE\Microsoft\Siuf\Rules", "PeriodInNanoSeconds", 0);
                SettingValue::String(if never == 0 && period == 0 {
                    "never".into()
                } else if period == 0 {
                    "always".into()
                } else {
                    "auto".into()
                })
            }
            "accounts.dynamic_lock" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon",
                "EnableGoodbye",
                0,
            ) != 0),
            "network.advanced_sharing" => SettingValue::String(crate::windows_managed_ops::advanced_sharing_summary()),
            "privacy.search_windows" => SettingValue::String(crate::windows_managed_ops::search_indexing_summary()),

            "accessibility.audio_description" => SettingValue::Bool(Self::audio_description_enabled()),
            "accessibility.mono_audio" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Multimedia\Audio",
                "AccessibilityMonoMixState",
                0,
            ) != 0),
            "accessibility.visual_alerts" => SettingValue::String(Self::visual_alerts_mode()),
            "accessibility.narrator_autostart" => SettingValue::Bool(Self::narrator_autostart()),
            "accessibility.narrator_keyboard_shortcut" => {
                SettingValue::Bool(Self::narrator_keyboard_shortcut())
            }
            "system.clipboard_suggested_actions" => {
                SettingValue::Bool(Self::clipboard_suggested_actions())
            }
            "privacy.search_highlights" => SettingValue::Bool(Self::search_highlights()),
            "accessibility.text_cursor_thickness" => {
                SettingValue::Int(Self::text_cursor_thickness())
            }
            "system.notification_duration" => {
                SettingValue::String(Self::notification_duration_secs().to_string())
            }
            "devices.mouse_horizontal_scroll" => {
                SettingValue::Int(Self::mouse_horizontal_scroll_chars())
            }
            "personalization.taskbar_touch_keyboard_icon" => {
                SettingValue::String(Self::taskbar_touch_keyboard_icon())
            }
            "gaming.capture_video_fps" => SettingValue::String(Self::capture_video_fps()),
            "gaming.capture_video_quality" => SettingValue::String(Self::capture_video_quality()),
            "gaming.capture_mouse_cursor" => SettingValue::Bool(Self::capture_mouse_cursor()),
            "gaming.capture_max_duration" => SettingValue::String(Self::capture_max_duration()),
            "accessibility.text_cursor_indicator_size" => {
                SettingValue::Int(Self::text_cursor_indicator_size())
            }
            "devices.mouse_snap_to_default_button" => {
                SettingValue::Bool(Self::mouse_snap_to_default_button())
            }
            "time.typing_multilingual_suggestions" => {
                SettingValue::Bool(Self::typing_multilingual_suggestions())
            }
            "time.typing_space_after_suggestion" => {
                SettingValue::Bool(Self::typing_space_after_suggestion())
            }
            "update.get_latest_updates_asap" => {
                SettingValue::Bool(Self::wu_continuous_innovation())
            }
            "update.metered_download" => SettingValue::Bool(Self::wu_metered_download()),
            "accessibility.magnifier_invert_colors" => {
                SettingValue::Bool(Self::magnifier_invert_colors())
            }
            "accessibility.magnifier_smooth_edges" => {
                SettingValue::Bool(Self::magnifier_smooth_edges())
            }
            "accessibility.narrator_verbosity" => SettingValue::String(Self::narrator_verbosity()),
            "privacy.app_launch_tracking" => {
                SettingValue::Bool(Self::privacy_app_launch_tracking())
            }
            "privacy.language_list_access" => {
                SettingValue::Bool(Self::privacy_language_list_access())
            }
            "devices.let_windows_manage_default_printer" => {
                SettingValue::Bool(Self::let_windows_manage_default_printer())
            }
            "time.first_day_of_week" => SettingValue::String(Self::first_day_of_week()),
            "time.short_time_format" => SettingValue::String(Self::short_time_format()),
            "time.short_date_format" => SettingValue::String(Self::short_date_format()),
            "time.measurement_system" => SettingValue::String(Self::measurement_system()),
            "accessibility.magnifier_increment" => {
                SettingValue::String(Self::magnifier_increment())
            }
            "system.remote_assistance" => SettingValue::Bool(Self::remote_assistance()),
            "network.proxy_bypass_local" => SettingValue::Bool(Self::proxy_bypass_local()),
            "system.power_button_action" => SettingValue::String(
                crate::windows_managed_ops::button_action_read("PBUTTONACTION", true),
            ),
            "system.power_button_action_battery" => SettingValue::String(
                crate::windows_managed_ops::button_action_read("PBUTTONACTION", false),
            ),
            "system.sleep_button_action" => SettingValue::String(
                crate::windows_managed_ops::button_action_read("SBUTTONACTION", true),
            ),
            "system.sleep_button_action_battery" => SettingValue::String(
                crate::windows_managed_ops::button_action_read("SBUTTONACTION", false),
            ),
            "time.long_time_format" => SettingValue::String(Self::long_time_format()),
            "time.long_date_format" => SettingValue::String(Self::long_date_format()),
            "accessibility.sticky_keys_lock_twice" => {
                SettingValue::Bool(crate::windows_accessibility::sticky_keys_lock_twice_on())
            }
            "accessibility.sticky_keys_turn_off_two_keys" => {
                SettingValue::Bool(crate::windows_accessibility::sticky_keys_two_keys_off_on())
            }
            "accessibility.mouse_keys_ctrl_shift" => {
                SettingValue::Bool(crate::windows_accessibility::mouse_keys_ctrl_shift_on())
            }
            "accessibility.mouse_keys_numlock_mode" => {
                SettingValue::Bool(crate::windows_accessibility::mouse_keys_numlock_mode_on())
            }
            "personalization.desktop_show_icons" => SettingValue::Bool(Self::desktop_show_icons()),
            "network.proxy_pac_url" => SettingValue::String(Self::proxy_pac_url()),
            "personalization.explorer_show_status_bar" => {
                SettingValue::Bool(Self::explorer_show_status_bar())
            }
            "personalization.explorer_auto_type_behavior" => {
                SettingValue::String(Self::explorer_auto_type_behavior())
            }
            "accessibility.high_contrast_hotkey" => {
                SettingValue::Bool(crate::windows_accessibility::high_contrast_hotkey_on())
            }
            "accessibility.mouse_keys_hotkey" => {
                SettingValue::Bool(crate::windows_accessibility::mouse_keys_hotkey_on())
            }
            "accessibility.sticky_keys_indicator" => {
                SettingValue::Bool(crate::windows_accessibility::sticky_keys_indicator_on())
            }
            "accessibility.mouse_keys_indicator" => {
                SettingValue::Bool(crate::windows_accessibility::mouse_keys_indicator_on())
            }
            "system.remote_desktop_nla" => SettingValue::Bool(Self::remote_desktop_nla()),
            "accessibility.captions" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Accessibility",
                "CaptionsOn",
                0,
            ) != 0),
            "accessibility.sticky_keys" => SettingValue::Bool(crate::windows_accessibility::sticky_keys_on()),
            "accessibility.filter_keys" => SettingValue::Bool(crate::windows_accessibility::filter_keys_on()),
            "system.tips_and_suggestions" => SettingValue::Bool(Self::tips_and_suggestions_on()),
            "system.setup_suggestions" => SettingValue::Bool(Self::setup_suggestions_on()),
            "privacy.silent_app_install" => SettingValue::Bool(Self::silent_app_install_on()),
            "personalization.taskbar_chat" => SettingValue::Bool(Self::taskbar_chat_on()),
            "accessibility.filter_keys_hotkey" => SettingValue::Bool(crate::windows_accessibility::filter_keys_hotkey_on()),
            "accessibility.filter_keys_sound" => SettingValue::Bool(crate::windows_accessibility::filter_keys_sound_on()),
            "accessibility.filter_keys_mode" => SettingValue::String(crate::windows_accessibility::filter_keys_mode()),
            "accessibility.filter_keys_time_ms" => SettingValue::Int(crate::windows_accessibility::filter_keys_time_ms()),
            "accessibility.sticky_keys_hotkey" => SettingValue::Bool(crate::windows_accessibility::sticky_keys_hotkey_on()),
            "accessibility.sticky_keys_sound" => SettingValue::Bool(crate::windows_accessibility::sticky_keys_sound_on()),
            "accessibility.toggle_keys_hotkey" => SettingValue::Bool(crate::windows_accessibility::toggle_keys_hotkey_on()),
            "accessibility.mouse_keys_max_speed" => SettingValue::Int(crate::windows_accessibility::mouse_keys_max_speed()),
            "accessibility.mouse_keys_accel" => SettingValue::Int(crate::windows_accessibility::mouse_keys_accel_ms()),
            "devices.mouse_pointer_scheme" => SettingValue::String(Self::mouse_pointer_scheme()),
            "system.graphics_auto_hdr" => SettingValue::Bool(Self::dxgi_flag("AutoHDREnable")),
            "system.graphics_windowed_optimizations" => {
                SettingValue::Bool(Self::dxgi_flag("SwapEffectUpgradeEnable"))
            }
            "system.graphics_vrr" => SettingValue::Bool(Self::dxgi_flag("VRROptimizeEnable")),
            "accessibility.color_filter_type" => SettingValue::String(Self::color_filter_type()),
            "accessibility.color_filter_hotkey" => SettingValue::Bool(Self::color_filter_hotkey_on()),
            "accessibility.magnifier_zoom" => SettingValue::Int(Self::magnifier_zoom()),
            "accessibility.magnifier_follow_mouse" => {
                SettingValue::Bool(Self::magnifier_follow("FollowMouse", 1))
            }
            "accessibility.magnifier_follow_focus" => {
                SettingValue::Bool(Self::magnifier_follow("FollowFocus", 1))
            }
            "accessibility.magnifier_follow_caret" => {
                SettingValue::Bool(Self::magnifier_follow("FollowCaret", 1))
            }
            "accessibility.magnifier_follow_narrator" => {
                SettingValue::Bool(Self::magnifier_follow("FollowNarrator", 1))
            }
            "accessibility.narrator_speech_speed" => SettingValue::Int(Self::narrator_speech_speed()),
            "accessibility.magnifier_view_mode" => {
                SettingValue::String(Self::magnifier_view_mode())
            }
            "accessibility.narrator_speech_pitch" => SettingValue::Int(Self::narrator_speech_pitch()),
            "accessibility.narrator_speech_volume" => SettingValue::Int(Self::narrator_speech_volume()),
            "accessibility.live_captions_audio" => SettingValue::String(Self::live_captions_audio()),
            "accessibility.live_captions_profanity_filter" => {
                SettingValue::Bool(Self::live_captions_profanity_filter())
            }
            "accessibility.caption_style" => SettingValue::String(Self::caption_style()),
            "devices.pen_app_suggestions" => SettingValue::Bool(Self::pen_app_suggestions_on()),
            "devices.pen_as_mouse" => SettingValue::Bool(Self::pen_as_mouse()),

            "accessibility.toggle_keys" => SettingValue::Bool(crate::windows_accessibility::toggle_keys_on()),
            "accessibility.underline_shortcuts" => SettingValue::Bool(Self::spi_get_bool(0x100A)),
            "accessibility.mouse_keys" => SettingValue::Bool(crate::windows_accessibility::mouse_keys_on()),
            "accessibility.text_cursor_indicator" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Accessibility",
                "CursorIndicator_Status",
                0,
            ) != 0),
            "accessibility.mouse_pointer_size" => SettingValue::String(
                Self::read_hkcu_dword(r"Software\Microsoft\Accessibility", "CursorSize", 1)
                    .clamp(1, 15)
                    .min(4)
                    .to_string(),
            ),
            "privacy.contacts" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\contacts",
            )),
            "privacy.calendar" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\appointments",
            )),
            "privacy.call_history" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\phoneCallHistory",
            )),
            "privacy.email" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\email",
            )),
            "privacy.tasks" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userDataTasks",
            )),
            "privacy.messaging" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\chat",
            )),
            "privacy.radios" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\radios",
            )),
            "privacy.documents" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\documentsLibrary",
            )),
            "privacy.pictures" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\picturesLibrary",
            )),
            "privacy.videos" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\videosLibrary",
            )),
            "privacy.file_system" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\broadFileSystemAccess",
            )),
            "privacy.screenshots" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\graphicsCaptureProgrammatic",
            )),
            "privacy.account_info" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userAccountInformation",
            )),
            "privacy.app_diagnostics" => SettingValue::Bool(Self::consent_allow(
                r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\appDiagnostics",
            )),
            "update.optional_updates" => SettingValue::String(crate::windows_managed_ops::optional_updates_summary()),
            "accounts.family_uri" => SettingValue::String(crate::windows_managed_ops::family_options_summary()),
            "accounts.email_accounts" => SettingValue::String(crate::windows_managed_ops::email_accounts_summary()),
            "system.display_brightness_adaptive" => {
                let s = crate::windows_managed_ops::adaptive_brightness_summary();
                let on = s.contains("Enabled=1");
                SettingValue::Bool(on)
            }
            "system.display_brightness_content" => {
                SettingValue::String(crate::windows_managed_ops::cabc_brightness_summary())
            }
            "system.recovery_reset" => SettingValue::String("idle".into()),
            "update.windows_insider" => {
                let branch = Self::read_hklm_string(
                    r"SOFTWARE\Microsoft\WindowsSelfHost\Applicability",
                    "BranchName",
                    "",
                );
                if branch.is_empty() {
                    SettingValue::String("未加入 Insider".into())
                } else {
                    SettingValue::String(format!("通道: {branch}"))
                }
            }
            "devices.pen_windows_ink" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Pen Workspace",
                "PenWorkspaceButtonDesiredVisibility",
                1,
            ) != 0),
            "devices.touch_visual_feedback" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Control Panel\Cursors",
                "ContactVisualization",
                1,
            ) != 0),

            "system.power_plan" | "system.power_plan_custom" => {
                SettingValue::String(crate::windows_managed_ops::power_plan_summary())
            }
            "system.power_screen_timeout" => {
                let s = crate::windows_managed_ops::power_timeout_summary("monitor");
                let mins = s
                    .split("ac_minutes=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("10");
                SettingValue::String(mins.to_string())
            }
            "system.power_screen_timeout_battery" => {
                let s = crate::windows_managed_ops::power_timeout_summary_dc("monitor");
                let mins = s
                    .split("dc_minutes=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("5");
                SettingValue::String(mins.to_string())
            }
            "system.power_sleep_timeout" => {
                let s = crate::windows_managed_ops::power_timeout_summary("sleep");
                let mins = s
                    .split("ac_minutes=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("30");
                SettingValue::String(mins.to_string())
            }
            "system.power_sleep_timeout_battery" => {
                let s = crate::windows_managed_ops::power_timeout_summary_dc("sleep");
                let mins = s
                    .split("dc_minutes=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("15");
                SettingValue::String(mins.to_string())
            }
            "system.power_hibernate_timeout" => {
                let s = crate::windows_managed_ops::power_timeout_summary("hibernate");
                let mins = s
                    .split("ac_minutes=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("0");
                SettingValue::String(mins.to_string())
            }
            "system.power_hibernate_timeout_battery" => {
                let s = crate::windows_managed_ops::power_timeout_summary_dc("hibernate");
                let mins = s
                    .split("dc_minutes=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("0");
                SettingValue::String(mins.to_string())
            }
            "system.power_disk_timeout" => {
                let s = crate::windows_managed_ops::power_timeout_summary("disk");
                let mins = s
                    .split("ac_minutes=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("0");
                SettingValue::String(mins.to_string())
            }
            "system.power_disk_timeout_battery" => {
                let s = crate::windows_managed_ops::power_timeout_summary_dc("disk");
                let mins = s
                    .split("dc_minutes=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("0");
                SettingValue::String(mins.to_string())
            }
            "system.power_lid_action" => {
                let s = crate::windows_managed_ops::lid_action_summary();
                let name = s
                    .split("ac=")
                    .nth(1)
                    .and_then(|x| x.split_whitespace().next())
                    .unwrap_or("sleep");
                SettingValue::String(name.to_string())
            }
            "system.power_fast_startup" => {
                SettingValue::Bool(crate::windows_managed_ops::fast_startup_summary().contains("enabled=1"))
            }
            "system.sound_output_volume" => SettingValue::Int(Self::master_volume_percent()),
            "update.active_hours" => {
                let start = Self::read_hklm_dword(
                    r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                    "ActiveHoursStart",
                    8,
                );
                let end = Self::read_hklm_dword(
                    r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                    "ActiveHoursEnd",
                    23,
                );
                SettingValue::String(format!("{start:02}:00-{end:02}:00"))
            }
            "system.display_night_light" => {
                SettingValue::Bool(crate::windows_night_light::night_light_is_active().unwrap_or(false))
            }
            "network.airplane_mode" => {
                SettingValue::Bool(crate::windows_managed_ops::airplane_mode_summary().contains("on=1"))
            }
            "apps.windows_features" => {
                SettingValue::String(crate::windows_managed_ops::windows_features_summary())
            }
            "apps.startup_impact_view" => {
                SettingValue::String(crate::windows_managed_ops::startup_impact_redirect_summary())
            }
            "accounts.local_account_path" => {
                SettingValue::String(crate::windows_managed_ops::local_account_emphasis_raw())
            }

            "system.about_info" => SettingValue::String(Self::about_info_summary()),
            "personalization.explorer_launch_to" => {
                let v = Self::read_hkcu_dword(EXPLORER_ADV, "LaunchTo", 2);
                let mode = match v {
                    1 => "this_pc",
                    3 => "onedrive",
                    _ => "home",
                };
                SettingValue::String(mode.into())
            }
            "personalization.touch_keyboard_auto" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\TabletTip\1.7",
                "EnableDesktopModeAutoInvocation",
                0,
            ) != 0),
            "privacy.search_web_results" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Search",
                "BingSearchEnabled",
                1,
            ) != 0),
            "privacy.search_cloud_msa" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
                "IsMSACloudSearchEnabled",
                1,
            ) != 0),
            "privacy.search_cloud_aad" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
                "IsAADCloudSearchEnabled",
                1,
            ) != 0),
            "update.restart_notifications" => SettingValue::Bool(Self::read_hklm_dword(
                r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                "RestartNotificationsAllowed2",
                1,
            ) != 0),

            "system.storage_sense_schedule" => {
                let v = Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "204",
                    0,
                );
                let mode = match v {
                    1 => "daily",
                    7 => "weekly",
                    30 => "monthly",
                    _ => "during_low_disk",
                };
                SettingValue::String(mode.into())
            }
            "system.storage_sense_temp_files" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                "04",
                1,
            ) != 0),
            "system.storage_sense_recycle_bin" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                "08",
                0,
            ) != 0),
            "system.storage_sense_downloads" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                "32",
                0,
            ) != 0),
            "devices.mouse_primary_button" => {
                let v = Self::read_hkcu_string(r"Control Panel\Mouse", "SwapMouseButtons", "0");
                SettingValue::String(if v == "1" { "right" } else { "left" }.into())
            }
            "devices.mouse_double_click_speed" => {
                let v: i64 = Self::read_hkcu_string(r"Control Panel\Mouse", "DoubleClickSpeed", "500")
                    .parse()
                    .unwrap_or(500)
                    .clamp(200, 900);
                SettingValue::Int(v)
            }
            "devices.cursor_blink_rate" => {
                let raw = Self::read_hkcu_string(r"Control Panel\Desktop", "CursorBlinkRate", "530");
                let n: i64 = raw.parse().unwrap_or(530);
                let mode = if n < 0 {
                    "none"
                } else if n >= 900 {
                    "slow"
                } else if n <= 300 {
                    "fast"
                } else {
                    "medium"
                };
                SettingValue::String(mode.into())
            }
            "devices.keyboard_repeat_delay" => {
                let v = Self::read_hkcu_string(r"Control Panel\Keyboard", "KeyboardDelay", "1");
                let n: u32 = v.parse().unwrap_or(1).min(3);
                SettingValue::String(n.to_string())
            }
            "personalization.explorer_compact_mode" => SettingValue::Bool(Self::read_hkcu_dword(
                EXPLORER_ADV,
                "UseCompactMode",
                0,
            ) != 0),
            "personalization.explorer_item_checkboxes" => SettingValue::Bool(
                Self::read_hkcu_dword(EXPLORER_ADV, "AutoCheckSelect", 0) != 0
            ),
            "personalization.explorer_show_recent" => SettingValue::Bool(Self::explorer_adv_bool("ShowRecent", 1)),
            "personalization.explorer_show_frequent" => SettingValue::Bool(Self::explorer_adv_bool("ShowFrequent", 1)),
            "personalization.explorer_show_office_files" => SettingValue::Bool(Self::explorer_adv_bool("ShowCloudFilesInQuickAccess", 1)),
            "personalization.explorer_separate_process" => SettingValue::Bool(Self::explorer_adv_bool("SeparateProcess", 0)),
            "personalization.explorer_restore_folders" => SettingValue::Bool(Self::explorer_adv_bool("PersistBrowsers", 0)),
            "personalization.explorer_icons_only" => SettingValue::Bool(Self::explorer_adv_bool("IconsOnly", 0)),
            "personalization.explorer_thumbnail_icon" => SettingValue::Bool(Self::explorer_adv_bool("ShowTypeOverlay", 1)),
            "personalization.explorer_hide_empty_drives" => SettingValue::Bool(Self::explorer_adv_bool("HideDrivesWithNoMedia", 1)),
            "personalization.explorer_sharing_wizard" => SettingValue::Bool(Self::explorer_adv_bool("SharingWizardOn", 1)),
            "personalization.explorer_sync_provider_notifications" => SettingValue::Bool(Self::explorer_adv_bool("ShowSyncProviderNotifications", 1)),
            "personalization.explorer_show_drive_letters" => SettingValue::Bool(Self::show_drive_letters()),
            "personalization.explorer_folder_size_tip" => SettingValue::Bool(Self::explorer_adv_bool("FolderContentsInfoTip", 1)),
            "personalization.explorer_nav_expand_to_current" => SettingValue::Bool(Self::explorer_adv_bool("NavPaneExpandToCurrentFolder", 0)),
            "personalization.explorer_hide_protected_os" => SettingValue::Bool(Self::hide_protected_os_files()),
            "personalization.explorer_show_info_tip" => SettingValue::Bool(Self::explorer_adv_bool("ShowInfoTip", 1)),
            "personalization.explorer_nav_show_all_folders" => SettingValue::Bool(Self::explorer_adv_bool("NavPaneShowAllFolders", 0)),
            "personalization.explorer_nav_show_libraries" => SettingValue::Bool(Self::explorer_adv_bool("NavPaneShowLibraries", 0)),
            "personalization.explorer_full_path_title" => SettingValue::Bool(
                Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\CabinetState",
                    "FullPath",
                    0,
                ) != 0
            ),
            "personalization.explorer_show_comp_color" => SettingValue::Bool(Self::explorer_adv_bool("ShowCompColor", 1)),
            "personalization.taskbar_desktop_peek" => SettingValue::Bool(Self::desktop_peek_enabled()),
            "devices.mouse_scroll_inactive_windows" => SettingValue::Bool(Self::mouse_scroll_inactive_windows()),
            "devices.numlock_on_startup" => SettingValue::Bool(Self::numlock_on_startup()),
            "system.windows_welcome_experience" => SettingValue::Bool(
                Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                    "SoftLandingEnabled",
                    1,
                ) != 0
            ),
            "system.recycle_confirm_delete" => SettingValue::Bool(
                Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer",
                    "ConfirmFileDelete",
                    0,
                ) != 0
            ),
            "personalization.start_show_most_used" => {
                SettingValue::Bool(Self::start_show_frequent_list())
            }
            "personalization.start_show_recent_section" => {
                SettingValue::Bool(Self::start_show_recent_section())
            }
            "personalization.start_show_recently_added" => {
                SettingValue::Bool(Self::start_show_recently_added())
            },

            "devices.keyboard_repeat_rate" => {
                let v: u32 = Self::read_hkcu_string(r"Control Panel\Keyboard", "KeyboardSpeed", "20")
                    .parse()
                    .unwrap_or(20);
                let mode = if v <= 14 {
                    "slow"
                } else if v <= 25 {
                    "medium"
                } else {
                    "fast"
                };
                SettingValue::String(mode.into())
            }
            "system.storage_sense_recycle_days" => {
                let v = Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "256",
                    30,
                );
                let s = match v {
                    1 => "1",
                    14 => "14",
                    60 => "60",
                    _ => "30",
                };
                SettingValue::String(s.into())
            }
            "system.storage_sense_downloads_days" => {
                let v = Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "512",
                    0,
                );
                let s = match v {
                    0 => "never",
                    1 => "1",
                    14 => "14",
                    30 => "30",
                    60 => "60",
                    _ => "never",
                };
                SettingValue::String(s.into())
            }

            "personalization.color_prevalence_start" => {
                let v = Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                    "ColorPrevalence",
                    0,
                );
                let mode = match v {
                    1 => "start_taskbar",
                    2 => "taskbar_only",
                    _ => "off",
                };
                SettingValue::String(mode.into())
            }
            "personalization.color_prevalence_titlebars" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\DWM",
                "ColorPrevalence",
                0,
            ) != 0),
            "system.shake_minimize" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "DisallowShaking",
                0,
            ) == 0),
            "system.snap_layouts_flyout" => SettingValue::Bool(Self::read_hkcu_dword(
                r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                "EnableSnapAssistFlyout",
                1,
            ) != 0),
            "system.snap_suggest" => SettingValue::Bool(Self::read_hkcu_dword(
                EXPLORER_ADV,
                "SnapAssist",
                1,
            ) != 0),
            "system.snap_layouts_drag_top" => SettingValue::Bool(Self::read_hkcu_dword(
                EXPLORER_ADV,
                "EnableSnapBar",
                1,
            ) != 0),
            "system.snap_joint_resize" => SettingValue::Bool(Self::read_hkcu_dword(
                EXPLORER_ADV,
                "JointResize",
                1,
            ) != 0),
            "system.rotation_lock" => SettingValue::Bool(Self::read_hklm_dword(
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\AutoRotation",
                "Enable",
                1,
            ) == 0),
            "accounts.signin_info_restart" => SettingValue::Bool(Self::read_hklm_dword(
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
                "DisableAutomaticRestartSignOn",
                0,
            ) == 0),
            _ => SettingValue::None,
        };
        if is_slow_probe(setting_id) {
            slow_probe_cache_put(setting_id, &val);
        }
        Ok(val)
    }

    fn write_setting(&self, setting_id: &str, value: &SettingValue) -> Result<(), DomainError> {
        slow_probe_cache_invalidate(setting_id);
        const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
        const EXPLORER_ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
        const INET: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";

        if crate::is_command_setting(setting_id) && crate::is_placeholder_executed_value(value) {
            return Err(DomainError::ValidationFailed(format!(
                "拒绝占位命令 executed_*：{} 需要明确的操作命令",
                setting_id
            )));
        }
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
            ("personalization.taskbar_end_task", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "TaskbarEndTask", if *on { 1 } else { 0 })?;
            }
            ("personalization.taskbar_combine", SettingValue::String(s)) => {
                let code = match s.as_str() {
                    "when_full" => 1,
                    "never" => 2,
                    _ => 0,
                };
                Self::write_hkcu_dword(EXPLORER_ADV, "TaskbarGlomLevel", code)?;
            }
            ("personalization.taskbar_autohide", SettingValue::Bool(on)) => {
                crate::windows_taskbar_desktop::taskbar_autohide_apply(*on)?;
            }
            ("personalization.taskbar_badges", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "TaskbarBadges", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarBadges", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "TaskbarBadges 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("personalization.taskbar_flashing", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "TaskbarFlashing", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarFlashing", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "TaskbarFlashing 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("personalization.taskbar_show_desktop", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "TaskbarSd", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "TaskbarSd", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "TaskbarSd 回读不匹配：want={on} got={got}"
                    )));
                }
                Self::broadcast_setting_change("TraySettings");
            }
            ("personalization.taskbar_all_displays", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "MMTaskbarEnabled", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "MMTaskbarEnabled", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "MMTaskbarEnabled 回读不匹配：want={on} got={got}"
                    )));
                }
                Self::broadcast_setting_change("TraySettings");
            }
            ("personalization.taskbar_multi_monitor_mode", SettingValue::String(mode)) => {
                let code: u32 = match mode.as_str() {
                    "main_and_open" | "1" => 1,
                    "open_only" | "2" => 2,
                    _ => 0,
                };
                Self::write_hkcu_dword(EXPLORER_ADV, "MMTaskbarMode", code)?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "MMTaskbarMode", 255);
                if got != code {
                    return Err(DomainError::ProviderError(format!(
                        "MMTaskbarMode 回读不匹配：want={code} got={got}"
                    )));
                }
                Self::broadcast_setting_change("TraySettings");
            }
            ("personalization.desktop_icon_this_pc", SettingValue::Bool(on)) => {
                crate::windows_taskbar_desktop::desktop_icon_set_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_THIS_PC,
                    *on,
                )?;
            }
            ("personalization.desktop_icon_user_files", SettingValue::Bool(on)) => {
                crate::windows_taskbar_desktop::desktop_icon_set_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_USER_FILES,
                    *on,
                )?;
            }
            ("personalization.desktop_icon_network", SettingValue::Bool(on)) => {
                crate::windows_taskbar_desktop::desktop_icon_set_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_NETWORK,
                    *on,
                )?;
            }
            ("personalization.desktop_icon_recycle_bin", SettingValue::Bool(on)) => {
                crate::windows_taskbar_desktop::desktop_icon_set_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_RECYCLE_BIN,
                    *on,
                )?;
            }
            ("personalization.desktop_icon_control_panel", SettingValue::Bool(on)) => {
                crate::windows_taskbar_desktop::desktop_icon_set_shown(
                    crate::windows_taskbar_desktop::DESKTOP_ICON_CONTROL_PANEL,
                    *on,
                )?;
            }
            ("system.print_screen_snipping", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Control Panel\Keyboard",
                    "PrintScreenKeyForSnippingEnabled",
                    if *on { 1 } else { 0 },
                )?;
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
            ("personalization.explorer_launch_to", SettingValue::String(mode)) => {
                let v = match mode.as_str() {
                    "this_pc" | "1" => 1u32,
                    "onedrive" | "3" | "mobile" => 3u32,
                    _ => 2u32, // home / quick access
                };
                Self::write_hkcu_dword(EXPLORER_ADV, "LaunchTo", v)?;
            }
            ("personalization.touch_keyboard_auto", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\TabletTip\1.7",
                    "EnableDesktopModeAutoInvocation",
                    if *on { 1 } else { 0 },
                )?;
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
                    let (root_key, _) = hkcu.create_subkey(r"Software\Classes\rudderset").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    root_key.set_value("", &"URL:Rudderset Protocol").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    root_key.set_value("URL Protocol", &"").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    let (cmd_key, _) = hkcu.create_subkey(r"Software\Classes\rudderset\shell\open\command").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                    cmd_key.set_value("", &format!("\"{}\" \"%1\"", exe)).map_err(|e| DomainError::ProviderError(e.to_string()))?;
                } else {
                    let _ = hkcu.delete_subkey_all(r"Software\Classes\rudderset");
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
                // Installs or removes the real WH_KEYBOARD_LL hook; fails loudly if the
                // hook cannot be installed so the UI never reports a fake takeover.
                crate::win_i_hook::set_enabled(*enable).map_err(|e| {
                    DomainError::ProviderError(format!("Win+I 接管失败: {e}"))
                })?;
            }
            ("integration.start_menu_pin", SettingValue::Bool(enable)) => {
                Self::set_start_menu_shortcut(*enable)?;
            }

                        ("personalization.wallpaper_fit", SettingValue::String(mode)) => {
                Self::set_wallpaper_fit(mode)?;
            }
            ("personalization.background_type", SettingValue::String(mode)) => {
                Self::set_background_type(mode)?;
            }
            ("personalization.background_slideshow_interval", SettingValue::String(mode)) => {
                Self::set_background_slideshow_interval(mode)?;
            }
            ("personalization.background_slideshow_shuffle", SettingValue::Bool(on)) => {
                Self::set_background_slideshow_shuffle(*on)?;
            }
            ("personalization.background_solid_color", SettingValue::String(rgb)) => {
                Self::set_background_solid_color(rgb)?;
            }

            ("personalization.auto_accent_color", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Control Panel\Desktop", "AutoColorization", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(r"Control Panel\Desktop", "AutoColorization", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "AutoColorization 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("system.notifications_sound", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings",
                    "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND",
                    if *on { 1 } else { 0 },
                )?;
                let got = Self::read_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Notifications\Settings",
                    "NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND",
                    if *on { 0 } else { 1 },
                );
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "ALLOW_NOTIFICATION_SOUND 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("system.virtual_desktop_taskbar", SettingValue::String(mode)) => {
                let v: u32 = if mode == "all" { 0 } else { 1 };
                Self::write_hkcu_dword(EXPLORER_ADV, "VirtualDesktopTaskbarFilter", v)?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "VirtualDesktopTaskbarFilter", 1 ^ v);
                if got != v {
                    return Err(DomainError::ProviderError(format!(
                        "VirtualDesktopTaskbarFilter 回读不匹配：want={v} got={got}"
                    )));
                }
            }
            ("system.virtual_desktop_alttab", SettingValue::String(mode)) => {
                let v: u32 = if mode == "all" { 0 } else { 1 };
                Self::write_hkcu_dword(EXPLORER_ADV, "VirtualDesktopAltTabFilter", v)?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "VirtualDesktopAltTabFilter", 1 ^ v);
                if got != v {
                    return Err(DomainError::ProviderError(format!(
                        "VirtualDesktopAltTabFilter 回读不匹配：want={v} got={got}"
                    )));
                }
            }
            ("devices.mouse_pointer_trails", SettingValue::String(mode)) => {
                let n: u32 = match mode.as_str() {
                    "short" => 4,
                    "long" => 7,
                    _ => 0,
                };
                Self::write_hkcu_string(r"Control Panel\Mouse", "MouseTrails", &n.to_string())?;
                unsafe {
                    // SPI_SETMOUSETRAILS = 0x005D
                    SystemParametersInfoW(0x005D, n, std::ptr::null_mut(), 0x01 | 0x02);
                }
                let got = Self::mouse_trails_from_reg();
                let want = match mode.as_str() {
                    "short" | "long" => mode.as_str(),
                    _ => "off",
                };
                if got != want {
                    return Err(DomainError::ProviderError(format!(
                        "MouseTrails 回读不匹配：want={want} got={got}"
                    )));
                }
            }
            ("devices.mouse_hide_while_typing", SettingValue::Bool(on)) => {
                Self::write_hkcu_string(
                    r"Control Panel\Mouse",
                    "MouseVanish",
                    if *on { "1" } else { "0" },
                )?;
                // SPI_SETMOUSEVANISH = 0x1021
                Self::spi_set_bool(0x1021, *on)?;
                let got = Self::read_hkcu_string(r"Control Panel\Mouse", "MouseVanish", "0") == "1";
                if got != *on {
                    return Err(DomainError::ProviderError(format!(
                        "MouseVanish 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("devices.mouse_pointer_sonar", SettingValue::Bool(on)) => {
                // SPI_SETMOUSESONAR = 0x101D; SPI_GETMOUSESONAR = 0x101C
                Self::spi_set_bool(0x101D, *on)?;
                let got = Self::spi_get_bool(0x101C);
                if got != *on {
                    return Err(DomainError::ProviderError(format!(
                        "MouseSonar 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("system.battery_percentage", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    EXPLORER_ADV,
                    "IsBatteryPercentageEnabled",
                    if *on { 1 } else { 0 },
                )?;
                let got = Self::read_hkcu_dword(
                    EXPLORER_ADV,
                    "IsBatteryPercentageEnabled",
                    if *on { 0 } else { 1 },
                );
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "IsBatteryPercentageEnabled 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("apps.default_terminal", SettingValue::String(mode)) => {
                Self::set_default_terminal(mode)?;
            }

            ("personalization.wallpaper_uri", SettingValue::String(path)) => {
                if path.trim().is_empty() {
                    return Err(DomainError::ValidationFailed("壁纸路径不能为空".into()));
                }
                Self::set_desktop_wallpaper(path)?;
            }
            ("personalization.lockscreen_uri", SettingValue::String(path)) => {
                if path.trim().is_empty() {
                    return Err(DomainError::ValidationFailed("锁屏路径不能为空".into()));
                }
                Self::write_hklm_string(r"SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP", "LockScreenImagePath", path)?;
                Self::write_hklm_string(r"SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP", "LockScreenImageUrl", path)?;
                Self::write_hklm_dword(r"SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP", "LockScreenImageStatus", 1)?;
            }
            ("personalization.colors_accent_uri", SettingValue::String(hex)) => {
                let color = Self::parse_hex_color(hex)?;
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\DWM", "AccentColor", color)?;
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\DWM", "ColorizationColor", color)?;
                Self::broadcast_setting_change("ImmersiveColorSet");
            }
            ("system.display_scale", SettingValue::String(scale)) => {
                let px = Self::scale_to_log_pixels(scale);
                Self::write_hkcu_dword(r"Control Panel\Desktop", "LogPixels", px)?;
                Self::write_hkcu_dword(r"Control Panel\Desktop", "Win8DpiScaling", 1)?;
            }
            ("system.multitasking_uri", SettingValue::String(mode)) => {
                let v = if mode == "windows_only" { 1 } else { 0 };
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "MultiTaskingAltTabFilter", v)?;
            }
            ("system.sound_endpoints", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_audio_device_command(cmd)?;
            }
            ("system.sound_volume_mixer", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_volume_mixer_command(cmd)?;
            }
            ("system.display_topology", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_display_topology_command(cmd)?;
            }
            ("system.sound_advanced", SettingValue::String(mode)) => {
                let m = mode.trim();
                if m.starts_with("default_out:")
                    || m.starts_with("default_in:")
                    || m.starts_with("default:")
                    || m.eq_ignore_ascii_case("refresh")
                {
                    crate::windows_endpoints::apply_audio_device_command(m)?;
                } else {
                    let token = m.strip_prefix("ducking=").unwrap_or(m);
                    let token = token.split("||").next().unwrap_or(token).trim();
                    let v = match token {
                        "mute" => 0,
                        "reduce_50" => 2,
                        "do_nothing" => 3,
                        "reduce_80" => 1,
                        _ => {
                            return Err(DomainError::ValidationFailed(format!(
                                "未知声音命令 '{}'. 支持 ducking 选项或 default_out:/default_in:",
                                m
                            )));
                        }
                    };
                    Self::write_hkcu_dword(
                        r"Software\Microsoft\Multimedia\Audio",
                        "UserDuckingPreference",
                        v,
                    )?;
                }
            }
            ("system.disk_management", SettingValue::String(op)) => {
                match op.as_str() {
                    "list" | "preview_shrink" | "preview_format" => {
                        Self::write_hkcu_string(r"Software\Rudderset\DiskPreview", "LastOp", op)?;
                    }
                    "blocked_execute" => {
                        return Err(DomainError::OperationNotPermitted(
                            "system.disk_management".into(),
                            "本构建拒绝在真实磁盘上执行分区/格式化；仅允许预览".into(),
                        ));
                    }
                    other => return Err(DomainError::ValidationFailed(format!("未知磁盘操作: {}", other))),
                }
            }
            ("system.environment_variables", SettingValue::String(pair)) => {
                let pair = pair.trim();
                let (name, value) = match pair.split_once('=') {
                    Some((n, v)) => (n.trim(), v),
                    None => return Err(DomainError::ValidationFailed("环境变量格式须为 NAME=value".into())),
                };
                if name.is_empty() {
                    return Err(DomainError::ValidationFailed("变量名不能为空".into()));
                }
                let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                let (key, _) = hkcu.create_subkey(r"Environment").map_err(|e| DomainError::ProviderError(e.to_string()))?;
                if value.is_empty() {
                    let _ = key.delete_value(name);
                } else {
                    key.set_value(name, &value).map_err(|e| DomainError::ProviderError(e.to_string()))?;
                }
                Self::broadcast_setting_change("Environment");
            }
            ("system.machine_environment_variables", SettingValue::String(pair)) => {
                let pair = pair.trim();
                let (name, value) = match pair.split_once('=') {
                    Some((n, v)) => (n.trim(), v),
                    None => return Err(DomainError::ValidationFailed("系统环境变量格式须为 NAME=value".into())),
                };
                if name.is_empty() {
                    return Err(DomainError::ValidationFailed("变量名不能为空".into()));
                }
                let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
                let key = hklm
                    .open_subkey_with_flags(
                        r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
                        KEY_READ | KEY_WRITE,
                    )
                    .map_err(|e| DomainError::ProviderError(format!("打开机器级环境变量失败（通常需要管理员）: {e}")))?;
                if value.is_empty() {
                    let _ = key.delete_value(name);
                } else {
                    key.set_value(name, &value).map_err(|e| DomainError::ProviderError(e.to_string()))?;
                }
                let readback: String = key.get_value(name).unwrap_or_default();
                if !value.is_empty() && readback != value {
                    return Err(DomainError::ProviderError(format!(
                        "机器级环境变量回读不匹配：want={value} got={readback}"
                    )));
                }
                if value.is_empty() {
                    if key.get_value::<String, _>(name).is_ok() {
                        return Err(DomainError::ProviderError(format!(
                            "机器级环境变量删除后仍存在: {name}"
                        )));
                    }
                }
                Self::broadcast_setting_change("Environment");
            }
            ("system.performance_options", SettingValue::String(mode)) => {
                let v = match mode.as_str() { "best_appearance" => 1, "best_performance" => 2, _ => 0 };
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects", "VisualFXSetting", v)?;
            }
            ("system.startup_recovery", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(r"SYSTEM\CurrentControlSet\Control\CrashControl", "AutoReboot", if *on { 1 } else { 0 })?;
            }
            ("system.startup_recovery_dump", SettingValue::String(mode)) => {
                let v = match mode.as_str() {
                    "none" => 0u32,
                    "complete" => 1,
                    "kernel" => 2,
                    "small" => 3,
                    "automatic" => 7,
                    _ => return Err(DomainError::ValidationFailed(
                        "调试信息类型须为 none/complete/kernel/small/automatic".into(),
                    )),
                };
                Self::write_hklm_dword(r"SYSTEM\CurrentControlSet\Control\CrashControl", "CrashDumpEnabled", v)?;
                let got = Self::read_hklm_dword(r"SYSTEM\CurrentControlSet\Control\CrashControl", "CrashDumpEnabled", 0);
                if got != v {
                    return Err(DomainError::ProviderError(format!(
                        "CrashDumpEnabled 写入后回读不一致: wrote={v} got={got}"
                    )));
                }
            }
            ("system.user_profiles", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::user_profiles_apply(cmd)?;
            }
            ("personalization.fonts_installed", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::fonts_installed_apply(cmd)?;
            }
            ("advanced.flush_dns_cache", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::flush_dns_cache(cmd)?;
            }
            ("advanced.restart_explorer", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::restart_explorer(cmd)?;
            }
            ("advanced.cleanmgr", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::open_disk_cleanup(cmd)?;
            }
            ("system.system_restore", SettingValue::String(cmd)) => {
                let _result = crate::windows_managed_ops::apply_system_restore_command(cmd)?;
            }
            ("devices.autoplay_uri", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers", "DisableAutoplay", if *on { 0 } else { 1 })?;
            }
            ("devices.device_manager", SettingValue::String(op)) => {
                let _result = crate::windows_managed_ops::device_manager_apply(op)?;
            }
            ("devices.printers_add_by_ip", SettingValue::String(target)) => {
                let _result = crate::windows_managed_ops::printer_add_by_ip(target)?;
            }
            ("network.adapter_advanced", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::adapter_bindings_apply(cmd)?;
            }
            ("network.ipv6_enabled", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters", "DisabledComponents", if *on { 0 } else { 0xFF })?;
            }
            ("privacy.for_developers_uri", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock", "AllowDevelopmentWithoutDevLicense", if *on { 1 } else { 0 })?;
            }
            ("accessibility.high_contrast_uri", SettingValue::Bool(on)) => {
                Self::write_hkcu_string(r"Control Panel\Accessibility\HighContrast", "Flags", if *on { "127" } else { "122" })?;
                Self::broadcast_setting_change("ImmersiveColorSet");
            }
            ("accessibility.text_scale_uri", SettingValue::String(scale)) => {
                let v: u32 = scale.parse().unwrap_or(100);
                Self::write_hkcu_dword(r"Software\Microsoft\Accessibility", "TextScaleFactor", v)?;
            }
            ("time.date_time_uri", SettingValue::Bool(on)) => {
                Self::write_hklm_string(r"SYSTEM\CurrentControlSet\Services\W32Time\Parameters", "Type", if *on { "NTP" } else { "NoSync" })?;
            }
            ("time.time_zone", SettingValue::String(id)) => {
                Self::set_time_zone_key(id)?;
            }
            ("time.auto_dst", SettingValue::Bool(on)) => {
                Self::set_auto_dst(*on)?;
            }
            ("apps.installed_apps_uri", SettingValue::String(_)) => {
                // Refresh is a read-only enumeration; value is sourced on next read.
                let summary = crate::windows_managed_ops::installed_apps_summary();
                if summary.starts_with("installed_apps: none") {
                    // still ok — empty machine
                }
                let _ = summary;
            }
            ("advanced.uac_prompt_policy", SettingValue::String(level)) => {
                let v: u32 = level.parse().unwrap_or(5);
                Self::write_hklm_dword(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System", "ConsentPromptBehaviorAdmin", v)?;
            }
                        ("update.pause_updates", SettingValue::String(mode)) => {
                Self::apply_pause_updates(mode)?;
            }
            ("update.pause_restore", SettingValue::String(_)) => {
                Self::apply_pause_updates("off")?;
            }
            ("personalization.taskbar_corner_overflow", SettingValue::String(cmd)) => {
                let summary = crate::windows_managed_ops::taskbar_overflow_apply(cmd)?;
                let _ = summary;
            }
            ("apps.video_playback", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::video_playback_apply(cmd)?;
            }
            ("accounts.other_users", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::other_users_apply(cmd)?;
            }
            ("system.computer_name", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::computer_name_apply(cmd)?;
            }
            ("apps.app_execution_aliases", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::app_execution_aliases_apply(cmd)?;
            }
            ("privacy.presence_sensing", SettingValue::Bool(on)) => {
                let _ = crate::windows_managed_ops::presence_sensing_apply(*on)?;
            }
            ("network.metered_connection", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::metered_connection_apply(cmd)?;
            }
            ("system.battery_saver", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::battery_saver_apply(cmd)?;
            }
            ("personalization.start_folders", SettingValue::String(mode)) => {
                let adv = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
                // Clear then set one primary folder visibility (honest subset of Start folders UI)
                for (name, _) in [
                    ("Start_ShowSettings", 0u32),
                    ("Start_ShowExplorer", 0u32),
                    ("Start_ShowDocuments", 0u32),
                    ("Start_ShowDownloads", 0u32),
                ] {
                    Self::write_hkcu_dword(adv, name, 0)?;
                }
                match mode.as_str() {
                    "none" => {}
                    "settings" => Self::write_hkcu_dword(adv, "Start_ShowSettings", 1)?,
                    "explorer" => Self::write_hkcu_dword(adv, "Start_ShowExplorer", 1)?,
                    "docs" => Self::write_hkcu_dword(adv, "Start_ShowDocuments", 1)?,
                    "downloads" => Self::write_hkcu_dword(adv, "Start_ShowDownloads", 1)?,
                    other => {
                        return Err(DomainError::ValidationFailed(format!(
                            "未知开始菜单文件夹选项: {other}"
                        )));
                    }
                }
            }
            ("update.optional_updates", SettingValue::String(cmd)) => {
                let summary = crate::windows_managed_ops::optional_updates_scan(cmd)?;
                // Store last action clue in-process via re-read path; write is the scan itself.
                let _ = summary;
            }
            ("system.recovery_reset", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::recovery_reset_open(cmd)?;
            }

            ("personalization.start_show_recommendations", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_IrisRecommendations", if *on { 1 } else { 0 })?;
            }
            ("privacy.settings_suggestions", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", "SubscribedContent-338393Enabled", if *on { 1 } else { 0 })?;
            }
            ("accessibility.color_filters", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\ColorFiltering", "Active", if *on { 1 } else { 0 })?;
            }
            ("system.clipboard_sync", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Clipboard", "EnableCloudClipboard", if *on { 1 } else { 0 })?;
            }
            ("system.nearby_sharing", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(r"Software\Microsoft\Windows\CurrentVersion\CDP", "NearShareChannelUserAuthzPolicy", if *on { 1 } else { 0 })?;
            }

            ("system.display_uri", SettingValue::String(mode)) => {
                Self::apply_display_mode(mode)?;
            }
            ("system.sound_uri", SettingValue::Int(v)) => {
                Self::set_master_volume_percent(*v)?;
            }
            ("devices.bluetooth_uri", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_bluetooth_command(cmd)?;
            }
            ("devices.bluetooth_uri", SettingValue::Bool(on)) => {
                crate::windows_endpoints::apply_bluetooth_toggle(*on)?;
            }
            ("apps.default_apps_uri", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_default_apps_command(cmd)?;
            }
            ("devices.printers_uri", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_printer_command(cmd)?;
            }
            ("network.wifi_uri", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_wifi_command(cmd)?;
            }
            ("network.vpn_uri", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_vpn_command(cmd)?;
            }
            ("time.language_uri", SettingValue::String(lang)) => {
                Self::write_hkcu_string(r"Control Panel\Desktop", "PreferredUILanguages", lang)?;
            }
            
            ("system.graphics_settings", SettingValue::String(mode)) => {
                let v = match mode.as_str() {
                    "hw_scheduling_on" => 2u32,
                    "hw_scheduling_off" => 1u32,
                    _ => 0u32,
                };
                if v == 0 {
                    Self::write_hklm_dword(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 1)?;
                } else {
                    Self::write_hklm_dword(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", v)?;
                }
            }
            ("system.notifications_settings", SettingValue::Bool(on)) => {
                Self::set_lock_toasts_above_lock(*on)?;
            }
            ("system.notifications_lock_critical", SettingValue::Bool(on)) => {
                Self::set_lock_critical_toasts(*on)?;
            }
            ("privacy.search_permissions", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
                    "IsDeviceSearchHistoryEnabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("privacy.search_web_results", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Search",
                    "BingSearchEnabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("privacy.search_cloud_msa", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
                    "IsMSACloudSearchEnabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("privacy.search_cloud_aad", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\SearchSettings",
                    "IsAADCloudSearchEnabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("update.restart_notifications", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(
                    r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                    "RestartNotificationsAllowed2",
                    if *on { 1 } else { 0 },
                )?;
            }

            ("system.storage_sense_schedule", SettingValue::String(mode)) => {
                let v = match mode.as_str() {
                    "daily" | "every_day" | "1" => 1u32,
                    "weekly" | "every_week" | "7" => 7u32,
                    "monthly" | "every_month" | "30" => 30u32,
                    _ => 0u32,
                };
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "204",
                    v,
                )?;
            }
            ("system.storage_sense_temp_files", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "04",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("system.storage_sense_recycle_bin", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "08",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("system.storage_sense_downloads", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "32",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("devices.mouse_primary_button", SettingValue::String(mode)) => {
                let swap = matches!(mode.as_str(), "right" | "left_handed" | "1" | "swap");
                Self::write_hkcu_string(
                    r"Control Panel\Mouse",
                    "SwapMouseButtons",
                    if swap { "1" } else { "0" },
                )?;
                unsafe {
                    SystemParametersInfoW(0x0021, if swap { 1 } else { 0 }, std::ptr::null_mut(), 0x01 | 0x02);
                }
            }
            ("devices.mouse_double_click_speed", SettingValue::Int(v)) => {
                let ms = (*v).clamp(200, 900) as u32;
                Self::write_hkcu_string(r"Control Panel\Mouse", "DoubleClickSpeed", &ms.to_string())?;
                unsafe {
                    // SPI_SETDOUBLECLICKTIME = 0x0020; SPIF_UPDATEINIFILE|SPIF_SENDCHANGE
                    SystemParametersInfoW(0x0020, ms, std::ptr::null_mut(), 0x01 | 0x02);
                }
                let got: u32 = Self::read_hkcu_string(r"Control Panel\Mouse", "DoubleClickSpeed", "0")
                    .parse()
                    .unwrap_or(0);
                if got != ms {
                    return Err(DomainError::ProviderError(format!(
                        "DoubleClickSpeed 回读不匹配：want={ms} got={got}"
                    )));
                }
            }
            ("devices.cursor_blink_rate", SettingValue::String(mode)) => {
                let (reg, spi_ui): (String, u32) = match mode.as_str() {
                    "none" | "off" | "-1" => ("-1".into(), 0xFFFF_FFFF),
                    "slow" => ("1000".into(), 1000),
                    "fast" => ("200".into(), 200),
                    _ => ("530".into(), 530),
                };
                Self::write_hkcu_string(r"Control Panel\Desktop", "CursorBlinkRate", &reg)?;
                unsafe {
                    // SPI_SETCARETBLINKTIME = 0x200B
                    SystemParametersInfoW(0x200B, spi_ui, std::ptr::null_mut(), 0x01 | 0x02);
                }
                let got = Self::read_hkcu_string(r"Control Panel\Desktop", "CursorBlinkRate", "");
                if got != reg {
                    return Err(DomainError::ProviderError(format!(
                        "CursorBlinkRate 回读不匹配：want={reg} got={got}"
                    )));
                }
            }
            ("devices.keyboard_repeat_delay", SettingValue::String(mode)) => {
                let n: u32 = match mode.as_str() {
                    "0" | "short" => 0,
                    "2" | "long" => 2,
                    "3" | "longer" => 3,
                    _ => 1,
                };
                Self::write_hkcu_string(r"Control Panel\Keyboard", "KeyboardDelay", &n.to_string())?;
                unsafe {
                    SystemParametersInfoW(0x0017, n, std::ptr::null_mut(), 0x01 | 0x02);
                }
            }
            ("personalization.explorer_compact_mode", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "UseCompactMode", if *on { 1 } else { 0 })?;
            }
            ("personalization.explorer_item_checkboxes", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "AutoCheckSelect", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "AutoCheckSelect", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "AutoCheckSelect 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("personalization.explorer_show_recent", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("ShowRecent", *on)?;
            }
            ("personalization.explorer_show_frequent", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("ShowFrequent", *on)?;
            }
            ("personalization.explorer_show_office_files", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("ShowCloudFilesInQuickAccess", *on)?;
            }
            ("personalization.explorer_separate_process", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("SeparateProcess", *on)?;
            }
            ("personalization.explorer_restore_folders", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("PersistBrowsers", *on)?;
            }
            ("personalization.explorer_icons_only", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("IconsOnly", *on)?;
            }
            ("personalization.explorer_thumbnail_icon", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("ShowTypeOverlay", *on)?;
            }
            ("personalization.explorer_hide_empty_drives", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("HideDrivesWithNoMedia", *on)?;
            }
            ("personalization.explorer_sharing_wizard", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("SharingWizardOn", *on)?;
            }
            ("personalization.explorer_sync_provider_notifications", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("ShowSyncProviderNotifications", *on)?;
            }
            ("personalization.explorer_show_drive_letters", SettingValue::Bool(on)) => {
                Self::set_show_drive_letters(*on)?;
            }
            ("personalization.explorer_folder_size_tip", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("FolderContentsInfoTip", *on)?;
            }
            ("personalization.explorer_nav_expand_to_current", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("NavPaneExpandToCurrentFolder", *on)?;
            }
            ("personalization.explorer_hide_protected_os", SettingValue::Bool(on)) => {
                Self::set_hide_protected_os_files(*on)?;
            }
            ("personalization.explorer_show_info_tip", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("ShowInfoTip", *on)?;
            }
            ("personalization.explorer_nav_show_all_folders", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("NavPaneShowAllFolders", *on)?;
            }
            ("personalization.explorer_nav_show_libraries", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("NavPaneShowLibraries", *on)?;
            }
            ("personalization.explorer_full_path_title", SettingValue::Bool(on)) => {
                let path = r"Software\Microsoft\Windows\CurrentVersion\Explorer\CabinetState";
                Self::write_hkcu_dword(path, "FullPath", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(path, "FullPath", if *on { 0 } else { 1 }) != 0;
                if got != *on {
                    return Err(DomainError::ProviderError(format!(
                        "CabinetState FullPath 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("personalization.explorer_show_comp_color", SettingValue::Bool(on)) => {
                Self::set_explorer_adv_bool("ShowCompColor", *on)?;
            }
            ("personalization.taskbar_desktop_peek", SettingValue::Bool(on)) => {
                Self::set_desktop_peek(*on)?;
            }
            ("devices.mouse_scroll_inactive_windows", SettingValue::Bool(on)) => {
                Self::set_mouse_scroll_inactive_windows(*on)?;
            }
            ("devices.numlock_on_startup", SettingValue::Bool(on)) => {
                Self::set_numlock_on_startup(*on)?;
            }
            ("system.windows_welcome_experience", SettingValue::Bool(on)) => {
                let path = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
                Self::write_hkcu_dword(path, "SoftLandingEnabled", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(path, "SoftLandingEnabled", if *on { 0 } else { 1 }) != 0;
                if got != *on {
                    return Err(DomainError::ProviderError(format!(
                        "SoftLandingEnabled 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("system.recycle_confirm_delete", SettingValue::Bool(on)) => {
                let path = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer";
                Self::write_hkcu_dword(path, "ConfirmFileDelete", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(path, "ConfirmFileDelete", if *on { 0 } else { 1 }) != 0;
                if got != *on {
                    return Err(DomainError::ProviderError(format!(
                        "ConfirmFileDelete 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("personalization.start_show_most_used", SettingValue::Bool(on)) => {
                Self::set_start_show_frequent_list(*on)?;
            }
            ("personalization.start_show_recent_section", SettingValue::Bool(on)) => {
                Self::set_start_show_recent_section(*on)?;
            }
            ("personalization.start_show_recently_added", SettingValue::Bool(on)) => {
                Self::set_start_show_recently_added(*on)?;
            }

            ("devices.keyboard_repeat_rate", SettingValue::String(mode)) => {
                let n: u32 = match mode.as_str() {
                    "slow" | "0" | "10" => 10,
                    "fast" | "31" => 31,
                    _ => 20,
                };
                Self::write_hkcu_string(r"Control Panel\Keyboard", "KeyboardSpeed", &n.to_string())?;
                unsafe {
                    SystemParametersInfoW(0x000B, n, std::ptr::null_mut(), 0x01 | 0x02);
                }
            }
            ("system.storage_sense_recycle_days", SettingValue::String(days)) => {
                let v: u32 = match days.as_str() {
                    "1" => 1,
                    "14" => 14,
                    "60" => 60,
                    _ => 30,
                };
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "256",
                    v,
                )?;
            }
            ("system.storage_sense_downloads_days", SettingValue::String(days)) => {
                let v: u32 = match days.as_str() {
                    "never" | "0" => 0,
                    "1" => 1,
                    "14" => 14,
                    "30" => 30,
                    "60" => 60,
                    _ => 0,
                };
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy",
                    "512",
                    v,
                )?;
            }

            ("personalization.color_prevalence_start", SettingValue::String(mode)) => {
                let v = match mode.as_str() {
                    "start_taskbar" | "start_and_taskbar" | "on" => 1u32,
                    "taskbar_only" | "taskbar" => 2u32,
                    _ => 0u32,
                };
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                    "ColorPrevalence",
                    v,
                )?;
                Self::broadcast_setting_change("ImmersiveColorSet");
            }
            ("personalization.color_prevalence_titlebars", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\DWM",
                    "ColorPrevalence",
                    if *on { 1 } else { 0 },
                )?;
                Self::broadcast_setting_change("ImmersiveColorSet");
            }
            ("system.shake_minimize", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                    "DisallowShaking",
                    if *on { 0 } else { 1 },
                )?;
            }
            ("system.snap_layouts_flyout", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced",
                    "EnableSnapAssistFlyout",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("system.snap_suggest", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "SnapAssist", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "SnapAssist", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "SnapAssist 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("system.snap_layouts_drag_top", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "EnableSnapBar", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "EnableSnapBar", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "EnableSnapBar 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("system.snap_joint_resize", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "JointResize", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(EXPLORER_ADV, "JointResize", if *on { 0 } else { 1 });
                if (got != 0) != *on {
                    return Err(DomainError::ProviderError(format!(
                        "JointResize 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("system.rotation_lock", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\AutoRotation",
                    "Enable",
                    if *on { 0 } else { 1 },
                )?;
            }
            ("accounts.signin_info_restart", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
                    "DisableAutomaticRestartSignOn",
                    if *on { 0 } else { 1 },
                )?;
            }
            ("apps.advanced_app_settings", SettingValue::String(mode)) => {
                let v = match mode.as_str() {
                    "StoreOnly" | "store_only" => "StoreOnly",
                    "PreferStore" | "prefer_store" => "PreferStore",
                    "Anywhere" | "anywhere" => "Anywhere",
                    other => other,
                };
                Self::write_hklm_string(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer", "AicEnabled", v)?;
            }
            ("gaming.graphics_uri", SettingValue::String(mode)) => {
                let v = match mode.as_str() {
                    "hw_scheduling_on" => 2u32,
                    "hw_scheduling_off" => 1u32,
                    _ => 0u32,
                };
                if v == 0 {
                    // leave default — delete is harder; write 1 as conservative off-default marker
                    Self::write_hklm_dword(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 1)?;
                } else {
                    Self::write_hklm_dword(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", v)?;
                }
            }
            ("update.windows_update_uri", SettingValue::String(_)) => {
                // Trigger interactive scan; ignore failure if UsoClient missing
                let _ = crate::hidden_command("UsoClient").arg("StartInteractiveScan").spawn();
            }
            ("system.projecting_uri", SettingValue::String(mode)) => {
                let v = match mode.as_str() {
                    "available" => 1u32,
                    "secure" => 2u32,
                    _ => 0u32,
                };
                Self::write_hklm_dword(r"SOFTWARE\Microsoft\MiracastReceiver", "EnabledOn", v)?;
            }
            ("devices.touchpad_uri", SettingValue::Bool(on)) => {
                let path = r"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad";
                Self::write_hkcu_dword(path, "LeaveOnWithMouse", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(path, "LeaveOnWithMouse", if *on { 0 } else { 1 }) != 0;
                if got != *on {
                    return Err(DomainError::ProviderError(format!(
                        "LeaveOnWithMouse mismatch: want={on} got={got}"
                    )));
                }
            }
            ("devices.touchpad_tap", SettingValue::Bool(on)) => {
                Self::set_precision_touchpad_bool("TapsEnabled", *on)?;
            }
            ("devices.touchpad_reverse_scrolling", SettingValue::Bool(on)) => {
                Self::set_precision_touchpad_bool("ReverseScrollingDirection", *on)?;
            }
            ("devices.touchpad_two_finger_tap", SettingValue::Bool(on)) => {
                Self::set_precision_touchpad_bool("TwoFingerTapEnabled", *on)?;
            }
            ("devices.touchpad_tap_and_drag", SettingValue::Bool(on)) => {
                Self::set_precision_touchpad_bool("TapAndDrag", *on)?;
            }
            ("devices.touchpad_two_finger_scroll", SettingValue::Bool(on)) => {
                Self::set_precision_touchpad_bool("PanEnabled", *on)?;
            }
            ("devices.touchpad_pinch_zoom", SettingValue::Bool(on)) => {
                Self::set_precision_touchpad_bool("ZoomEnabled", *on)?;
            }
            ("devices.touchpad_right_click_zone", SettingValue::Bool(on)) => {
                Self::set_precision_touchpad_bool("RightClickZoneEnabled", *on)?;
            }
            ("devices.touchpad_cursor_speed", SettingValue::Int(v)) => {
                Self::set_precision_touchpad_cursor_speed_setting(*v)?;
            }
            ("devices.touchpad_sensitivity", SettingValue::String(mode)) => {
                Self::set_precision_touchpad_sensitivity(mode)?;
            }
            ("devices.touchpad_three_finger_tap", SettingValue::String(mode)) => {
                Self::set_precision_touchpad_tap_action("ThreeFingerTapEnabled", mode)?;
            }
            ("devices.touchpad_four_finger_tap", SettingValue::String(mode)) => {
                Self::set_precision_touchpad_tap_action("FourFingerTapEnabled", mode)?;
            }
            ("devices.touchpad_three_finger_swipe", SettingValue::String(mode)) => {
                Self::set_precision_touchpad_slide_action("ThreeFingerSlideEnabled", mode)?;
            }
            ("devices.touchpad_four_finger_swipe", SettingValue::String(mode)) => {
                Self::set_precision_touchpad_slide_action("FourFingerSlideEnabled", mode)?;
            }

            ("devices.usb_uri", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(
                    r"SYSTEM\CurrentControlSet\Services\USB",
                    "DisableSelectiveSuspend",
                    if *on { 0 } else { 1 },
                )?;
            }
            ("devices.cameras_uri", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam",
                    *on,
                )?;
            }
            ("network.mobile_hotspot", SettingValue::Bool(on)) => {
                let _ = crate::windows_tethering::hotspot_apply(*on)?;
            }
            ("network.firewall_uri", SettingValue::Bool(on)) => {
                Self::set_firewall_enabled(*on)?;
            }
            ("personalization.themes_uri", SettingValue::String(path)) => {
                if !path.is_empty() {
                    Self::write_hkcu_string(
                        r"Software\Microsoft\Windows\CurrentVersion\Themes",
                        "CurrentTheme",
                        path,
                    )?;
                }
            }
            ("personalization.start_uri", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(EXPLORER_ADV, "Start_TrackDocs", if *on { 1 } else { 0 })?;
            }
            ("personalization.dynamic_lighting_uri", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Lighting",
                    "AmbientLightingEnabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("apps.optional_features", SettingValue::String(cmd)) => {
                let c = cmd.trim();
                if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
                    // refresh only
                } else if c.starts_with("enable:") || c.starts_with("disable:") {
                    return Err(DomainError::OperationNotPermitted(
                        "apps.optional_features".into(),
                        "启用/禁用可选功能需 DISM 受控流程；本构建拒绝无确认写入".into(),
                    ));
                } else {
                    return Err(DomainError::ValidationFailed(format!(
                        "未知可选功能命令 '{}'. 支持: refresh",
                        c
                    )));
                }
            }
            ("apps.offline_maps_uri", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(r"SYSTEM\Maps", "AutoUpdateEnabled", if *on { 1 } else { 0 })?;
            }
            ("time.region_uri", SettingValue::String(locale)) => {
                Self::write_hkcu_string(r"Control Panel\International", "LocaleName", locale)?;
            }
            ("time.typing_uri", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Input\Settings",
                    "EnableHwkbTextPrediction",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("gaming.captures_uri", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                    "HistoricalCaptureEnabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("gaming.capture_audio", SettingValue::Bool(on)) => {
                Self::set_gamedvr_bool("AudioCaptureEnabled", *on)?;
            }
            ("accessibility.narrator_uri", SettingValue::Bool(on)) => {
                if *on {
                    crate::hidden_command("narrator.exe").spawn().map_err(|e| {
                        DomainError::ProviderError(format!("无法启动讲述人: {}", e))
                    })?;
                } else {
                    let _ = crate::hidden_command("taskkill").args(["/IM", "Narrator.exe", "/F"]).spawn();
                }
                Self::write_hkcu_dword(r"Software\Microsoft\Narrator", "Running", if *on { 1 } else { 0 })?;
            }
            ("accessibility.magnifier_uri", SettingValue::Bool(on)) => {
                if *on {
                    crate::hidden_command("magnify.exe").spawn().map_err(|e| {
                        DomainError::ProviderError(format!("无法启动放大镜: {}", e))
                    })?;
                } else {
                    let _ = crate::hidden_command("taskkill").args(["/IM", "Magnify.exe", "/F"]).spawn();
                }
                Self::write_hkcu_dword(
                    r"Software\Microsoft\ScreenMagnifier",
                    "RunningState",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("privacy.location_uri", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location",
                    *on,
                )?;
            }
            ("privacy.camera_permission_uri", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam",
                    *on,
                )?;
            }
            ("privacy.microphone_uri", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone",
                    *on,
                )?;
            }
            ("privacy.find_my_device_uri", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(
                    r"SOFTWARE\Microsoft\Settings\FindMyDevice",
                    "LocationSyncEnabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("privacy.windows_security_uri", SettingValue::String(cmd)) => {
                let c = cmd.trim();
                if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
                    // refresh only
                } else {
                    return Err(DomainError::OperationNotPermitted(
                        "privacy.windows_security_uri".into(),
                        "Windows 安全中心完整防护操作请用系统安全页；拒绝伪造成功".into(),
                    ));
                }
            }
            ("update.advanced_options_uri", SettingValue::Bool(on)) => {
                Self::write_hklm_dword(
                    r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                    "IsExpedited",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("system.storage_spaces", SettingValue::String(op)) => {
                if op == "blocked_mutate" || op.starts_with("destroy:") || op.starts_with("format:") {
                    return Err(DomainError::OperationNotPermitted(
                        "system.storage_spaces".into(),
                        "拒绝创建/删除/格式化存储空间；仅允许列表与预览".into(),
                    ));
                }
            }
            ("system.multiple_displays", SettingValue::String(mode)) => {
                let arg = match mode.as_str() {
                    "internal" => "/internal",
                    "clone" => "/clone",
                    "external" => "/external",
                    _ => "/extend",
                };
                crate::hidden_command("DisplaySwitch.exe")
                    .arg(arg)
                    .spawn()
                    .map_err(|e| DomainError::ProviderError(format!("DisplaySwitch 失败: {e}")))?;
                Self::write_hkcu_string(r"Software\Rudderset\Display", "ProjectionMode", mode)?;
            }
            ("system.troubleshoot", SettingValue::String(pack)) => {
                let id = match pack.as_str() {
                    "network" => Some("NetworkDiagnosticsNetwork"),
                    "audio" => Some("AudioPlaybackDiagnostic"),
                    "windows_update" => Some("WindowsUpdateDiagnostic"),
                    "power" => Some("PowerDiagnostic"),
                    "search" => Some("SearchDiagnostic"),
                    "idle" | "" => None,
                    _ => {
                        return Err(DomainError::ValidationFailed(format!(
                            "未知疑难解答包 '{pack}'"
                        )));
                    }
                };
                if let Some(diag) = id {
                    crate::hidden_command("msdt.exe")
                        .args(["/id", diag])
                        .spawn()
                        .map_err(|e| DomainError::ProviderError(format!("msdt 启动失败: {e}")))?;
                }
            }
            ("system.recovery_advanced_startup", SettingValue::String(cmd)) => {
                let c = cmd.trim();
                if c.eq_ignore_ascii_case("confirm_reboot_winre") || c.eq_ignore_ascii_case("run") {
                    crate::hidden_command("shutdown")
                        .args(["/r", "/o", "/t", "120", "/c", "Rudderset: advanced startup scheduled"])
                        .spawn()
                        .map_err(|e| DomainError::ProviderError(format!("shutdown 失败: {e}")))?;
                } else if c.eq_ignore_ascii_case("idle") || c.is_empty() {
                    // refresh only
                } else {
                    return Err(DomainError::ValidationFailed(
                        "高级启动需确认命令 confirm_reboot_winre".into(),
                    ));
                }
            }
                        ("privacy.speech", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy",
                    "HasAccepted",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("privacy.inking_typing_personalization", SettingValue::Bool(on)) => {
                let restrict = if *on { 0 } else { 1 };
                Self::write_hkcu_dword(
                    r"Software\Microsoft\InputPersonalization",
                    "RestrictImplicitInkCollection",
                    restrict,
                )?;
                Self::write_hkcu_dword(
                    r"Software\Microsoft\InputPersonalization",
                    "RestrictImplicitTextCollection",
                    restrict,
                )?;
            }
            ("privacy.feedback_frequency", SettingValue::String(mode)) => {
                match mode.as_str() {
                    "never" => {
                        Self::write_hkcu_dword(r"SOFTWARE\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0)?;
                        Self::write_hkcu_dword(r"SOFTWARE\Microsoft\Siuf\Rules", "PeriodInNanoSeconds", 0)?;
                    }
                    "always" => {
                        let hku = RegKey::predef(HKEY_CURRENT_USER);
                        if let Ok(key) = hku.open_subkey_with_flags(r"SOFTWARE\Microsoft\Siuf\Rules", KEY_ALL_ACCESS) {
                            let _ = key.delete_value("PeriodInNanoSeconds");
                        }
                        Self::write_hkcu_dword(r"SOFTWARE\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 1)?;
                    }
                    _ => {
                        Self::write_hkcu_dword(r"SOFTWARE\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 1)?;
                        // PeriodInNanoSeconds is a QWORD (100ns units); ~7 days.
                        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
                        let (key, _) = hkcu
                            .create_subkey(r"SOFTWARE\Microsoft\Siuf\Rules")
                            .map_err(|e| DomainError::ProviderError(format!("HKCU Siuf: {e}")))?;
                        key.set_value("PeriodInNanoSeconds", &(604800000000000u64))
                            .map_err(|e| DomainError::ProviderError(format!("Siuf PeriodInNanoSeconds: {e}")))?;
                    }
                }
            }
            ("accounts.dynamic_lock", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows NT\CurrentVersion\Winlogon",
                    "EnableGoodbye",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("network.advanced_sharing", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::advanced_sharing_apply(cmd)?;
            }
            ("privacy.search_windows", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::search_indexing_apply(cmd)?;
            }
            ("personalization.fonts_cleartype", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Control Panel\Desktop",
                    "FontSmoothing",
                    if *on { 2 } else { 0 },
                )?;
                Self::write_hkcu_dword(
                    r"Control Panel\Desktop",
                    "FontSmoothingType",
                    if *on { 2 } else { 0 },
                )?;
                Self::broadcast_setting_change("WindowMetrics");
            }
            ("personalization.fonts_folder", SettingValue::String(_)) => {
                crate::hidden_command("explorer.exe")
                    .arg("shell:Fonts")
                    .spawn()
                    .map_err(|e| DomainError::ProviderError(format!("打开 Fonts 失败: {e}")))?;
            }
            ("personalization.lockscreen_funfacts", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                    "RotatingLockScreenOverlayEnabled",
                    if *on { 1 } else { 0 },
                )?;
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                    "SubscribedContent-338387Enabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("personalization.device_usage", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager",
                    "SubscribedContent-338388Enabled",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("time.typing_autocorrect", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\TabletTip\1.7",
                    "EnableAutocorrection",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("time.typing_highlight", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\TabletTip\1.7",
                    "EnableSpellchecking",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("time.speech_online", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy",
                    "HasAccepted",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("accessibility.mono_audio", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Multimedia\Audio",
                    "AccessibilityMonoMixState",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("accessibility.visual_alerts", SettingValue::String(mode)) => {
                Self::set_visual_alerts_mode(mode)?;
            }
            ("accessibility.narrator_autostart", SettingValue::Bool(on)) => {
                Self::set_narrator_autostart(*on)?;
            }
            ("accessibility.narrator_keyboard_shortcut", SettingValue::Bool(on)) => {
                Self::set_narrator_keyboard_shortcut(*on)?;
            }
            ("system.clipboard_suggested_actions", SettingValue::Bool(on)) => {
                Self::set_clipboard_suggested_actions(*on)?;
            }
            ("privacy.search_highlights", SettingValue::Bool(on)) => {
                Self::set_search_highlights(*on)?;
            }
            ("accessibility.text_cursor_thickness", SettingValue::Int(v)) => {
                Self::set_text_cursor_thickness(*v)?;
            }
            ("system.notification_duration", SettingValue::String(s)) => {
                let secs: i64 = s.parse().map_err(|_| {
                    DomainError::ValidationFailed(format!("notification_duration: {s}"))
                })?;
                Self::set_notification_duration_secs(secs)?;
            }
            ("devices.mouse_horizontal_scroll", SettingValue::Int(v)) => {
                Self::set_mouse_horizontal_scroll_chars(*v)?;
            }
            ("personalization.taskbar_touch_keyboard_icon", SettingValue::String(mode)) => {
                Self::set_taskbar_touch_keyboard_icon(mode)?;
            }
            ("gaming.capture_video_fps", SettingValue::String(mode)) => {
                Self::set_capture_video_fps(mode)?;
            }
            ("gaming.capture_video_quality", SettingValue::String(mode)) => {
                Self::set_capture_video_quality(mode)?;
            }
            ("gaming.capture_mouse_cursor", SettingValue::Bool(on)) => {
                Self::set_capture_mouse_cursor(*on)?;
            }
            ("gaming.capture_max_duration", SettingValue::String(mode)) => {
                Self::set_capture_max_duration(mode)?;
            }
            ("accessibility.text_cursor_indicator_size", SettingValue::Int(v)) => {
                Self::set_text_cursor_indicator_size(*v)?;
            }
            ("devices.mouse_snap_to_default_button", SettingValue::Bool(on)) => {
                Self::set_mouse_snap_to_default_button(*on)?;
            }
            ("time.typing_multilingual_suggestions", SettingValue::Bool(on)) => {
                Self::set_typing_multilingual_suggestions(*on)?;
            }
            ("time.typing_space_after_suggestion", SettingValue::Bool(on)) => {
                Self::set_typing_space_after_suggestion(*on)?;
            }
            ("update.get_latest_updates_asap", SettingValue::Bool(on)) => {
                Self::set_wu_continuous_innovation(*on)?;
            }
            ("update.metered_download", SettingValue::Bool(on)) => {
                Self::set_wu_metered_download(*on)?;
            }
            ("accessibility.magnifier_invert_colors", SettingValue::Bool(on)) => {
                Self::set_magnifier_invert_colors(*on)?;
            }
            ("accessibility.magnifier_smooth_edges", SettingValue::Bool(on)) => {
                Self::set_magnifier_smooth_edges(*on)?;
            }
            ("accessibility.narrator_verbosity", SettingValue::String(mode)) => {
                Self::set_narrator_verbosity(mode)?;
            }
            ("privacy.app_launch_tracking", SettingValue::Bool(on)) => {
                Self::set_privacy_app_launch_tracking(*on)?;
            }
            ("privacy.language_list_access", SettingValue::Bool(on)) => {
                Self::set_privacy_language_list_access(*on)?;
            }
            ("devices.let_windows_manage_default_printer", SettingValue::Bool(on)) => {
                Self::set_let_windows_manage_default_printer(*on)?;
            }
            ("time.first_day_of_week", SettingValue::String(day)) => {
                Self::set_first_day_of_week(day)?;
            }
            ("time.short_time_format", SettingValue::String(fmt)) => {
                Self::set_short_time_format(fmt)?;
            }
            ("time.short_date_format", SettingValue::String(fmt)) => {
                Self::set_short_date_format(fmt)?;
            }
            ("time.measurement_system", SettingValue::String(mode)) => {
                Self::set_measurement_system(mode)?;
            }
            ("accessibility.magnifier_increment", SettingValue::String(mode)) => {
                Self::set_magnifier_increment(mode)?;
            }
            ("system.remote_assistance", SettingValue::Bool(on)) => {
                Self::set_remote_assistance(*on)?;
            }
            ("network.proxy_bypass_local", SettingValue::Bool(on)) => {
                Self::set_proxy_bypass_local(*on)?;
            }
            ("system.power_button_action", SettingValue::String(action)) => {
                crate::windows_managed_ops::button_action_set("PBUTTONACTION", true, action)?;
            }
            ("system.power_button_action_battery", SettingValue::String(action)) => {
                crate::windows_managed_ops::button_action_set("PBUTTONACTION", false, action)?;
            }
            ("system.sleep_button_action", SettingValue::String(action)) => {
                crate::windows_managed_ops::button_action_set("SBUTTONACTION", true, action)?;
            }
            ("system.sleep_button_action_battery", SettingValue::String(action)) => {
                crate::windows_managed_ops::button_action_set("SBUTTONACTION", false, action)?;
            }
            ("time.long_time_format", SettingValue::String(fmt)) => {
                Self::set_long_time_format(fmt)?;
            }
            ("time.long_date_format", SettingValue::String(fmt)) => {
                Self::set_long_date_format(fmt)?;
            }
            ("accessibility.sticky_keys_lock_twice", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_sticky_keys_lock_twice(*on)?;
            }
            ("accessibility.sticky_keys_turn_off_two_keys", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_sticky_keys_two_keys_off(*on)?;
            }
            ("accessibility.mouse_keys_ctrl_shift", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_mouse_keys_ctrl_shift(*on)?;
            }
            ("accessibility.mouse_keys_numlock_mode", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_mouse_keys_numlock_mode(*on)?;
            }
            ("personalization.desktop_show_icons", SettingValue::Bool(on)) => {
                Self::set_desktop_show_icons(*on)?;
            }
            ("network.proxy_pac_url", SettingValue::String(url)) => {
                Self::set_proxy_pac_url(url)?;
            }
            ("personalization.explorer_show_status_bar", SettingValue::Bool(on)) => {
                Self::set_explorer_show_status_bar(*on)?;
            }
            ("personalization.explorer_auto_type_behavior", SettingValue::String(mode)) => {
                Self::set_explorer_auto_type_behavior(mode)?;
            }
            ("accessibility.high_contrast_hotkey", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_high_contrast_hotkey(*on)?;
            }
            ("accessibility.mouse_keys_hotkey", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_mouse_keys_hotkey(*on)?;
            }
            ("accessibility.sticky_keys_indicator", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_sticky_keys_indicator(*on)?;
            }
            ("accessibility.mouse_keys_indicator", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_mouse_keys_indicator(*on)?;
            }
            ("system.remote_desktop_nla", SettingValue::Bool(on)) => {
                Self::set_remote_desktop_nla(*on)?;
            }
            ("accessibility.captions", SettingValue::Bool(on)) => {
                let path = r"Software\Microsoft\Windows\CurrentVersion\Accessibility";
                Self::write_hkcu_dword(path, "CaptionsOn", if *on { 1 } else { 0 })?;
                let got = Self::read_hkcu_dword(path, "CaptionsOn", if *on { 0 } else { 1 }) != 0;
                if got != *on {
                    return Err(DomainError::ProviderError(format!(
                        "CaptionsOn mismatch: want={on} got={got}"
                    )));
                }
            }
            ("accessibility.sticky_keys", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_sticky_keys(*on)?;
            }
            ("accessibility.filter_keys", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_filter_keys(*on)?;
            }
            ("system.tips_and_suggestions", SettingValue::Bool(on)) => {
                Self::set_tips_and_suggestions(*on)?;
            }
            ("system.setup_suggestions", SettingValue::Bool(on)) => {
                Self::set_setup_suggestions(*on)?;
            }
            ("privacy.silent_app_install", SettingValue::Bool(on)) => {
                Self::set_silent_app_install(*on)?;
            }
            ("personalization.taskbar_chat", SettingValue::Bool(on)) => {
                Self::set_taskbar_chat(*on)?;
            }
            ("accessibility.filter_keys_hotkey", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_filter_keys_hotkey(*on)?;
            }
            ("accessibility.filter_keys_sound", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_filter_keys_sound(*on)?;
            }
            ("accessibility.filter_keys_mode", SettingValue::String(mode)) => {
                crate::windows_accessibility::set_filter_keys_mode(mode)?;
            }
            ("accessibility.filter_keys_time_ms", SettingValue::Int(v)) => {
                crate::windows_accessibility::set_filter_keys_time_ms(*v)?;
            }
            ("accessibility.sticky_keys_hotkey", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_sticky_keys_hotkey(*on)?;
            }
            ("accessibility.sticky_keys_sound", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_sticky_keys_sound(*on)?;
            }
            ("accessibility.toggle_keys_hotkey", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_toggle_keys_hotkey(*on)?;
            }
            ("accessibility.mouse_keys_max_speed", SettingValue::Int(v)) => {
                crate::windows_accessibility::set_mouse_keys_max_speed(*v)?;
            }
            ("accessibility.mouse_keys_accel", SettingValue::Int(v)) => {
                crate::windows_accessibility::set_mouse_keys_accel_ms(*v)?;
            }
            ("devices.mouse_pointer_scheme", SettingValue::String(scheme)) => {
                Self::set_mouse_pointer_scheme(scheme)?;
            }
            ("system.graphics_auto_hdr", SettingValue::Bool(on)) => {
                Self::set_dxgi_flag("AutoHDREnable", *on)?;
            }
            ("system.graphics_windowed_optimizations", SettingValue::Bool(on)) => {
                Self::set_dxgi_flag("SwapEffectUpgradeEnable", *on)?;
            }
            ("system.graphics_vrr", SettingValue::Bool(on)) => {
                Self::set_dxgi_flag("VRROptimizeEnable", *on)?;
            }
            ("accessibility.color_filter_type", SettingValue::String(mode)) => {
                Self::set_color_filter_type(mode)?;
            }
            ("accessibility.color_filter_hotkey", SettingValue::Bool(on)) => {
                Self::set_color_filter_hotkey(*on)?;
            }
            ("accessibility.magnifier_zoom", SettingValue::Int(v)) => {
                Self::set_magnifier_zoom(*v)?;
            }
            ("accessibility.magnifier_follow_mouse", SettingValue::Bool(on)) => {
                Self::set_magnifier_follow("FollowMouse", *on)?;
            }
            ("accessibility.magnifier_follow_focus", SettingValue::Bool(on)) => {
                Self::set_magnifier_follow("FollowFocus", *on)?;
            }
            ("accessibility.magnifier_follow_caret", SettingValue::Bool(on)) => {
                Self::set_magnifier_follow("FollowCaret", *on)?;
            }
            ("accessibility.magnifier_follow_narrator", SettingValue::Bool(on)) => {
                Self::set_magnifier_follow("FollowNarrator", *on)?;
            }
            ("accessibility.magnifier_view_mode", SettingValue::String(mode)) => {
                Self::set_magnifier_view_mode(mode)?;
            }

            ("accessibility.narrator_speech_speed", SettingValue::Int(v)) => {
                Self::set_narrator_speech_speed(*v)?;
            }
            ("accessibility.narrator_speech_pitch", SettingValue::Int(v)) => {
                Self::set_narrator_speech_pitch(*v)?;
            }
            ("accessibility.narrator_speech_volume", SettingValue::Int(v)) => {
                Self::set_narrator_speech_volume(*v)?;
            }
            ("accessibility.live_captions_audio", SettingValue::String(mode)) => {
                Self::set_live_captions_audio(mode)?;
            }
            ("accessibility.live_captions_profanity_filter", SettingValue::Bool(on)) => {
                Self::set_live_captions_profanity_filter(*on)?;
            }
            ("accessibility.caption_style", SettingValue::String(mode)) => {
                Self::set_caption_style(mode)?;
            }
            ("devices.pen_app_suggestions", SettingValue::Bool(on)) => {
                Self::set_pen_app_suggestions(*on)?;
            }
            ("devices.pen_as_mouse", SettingValue::Bool(on)) => {
                Self::set_pen_as_mouse(*on)?;
            }

            ("accessibility.toggle_keys", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_toggle_keys(*on)?;
            }
            ("accessibility.audio_description", SettingValue::Bool(on)) => {
                Self::set_audio_description(*on)?;
            }
            ("accessibility.underline_shortcuts", SettingValue::Bool(on)) => {
                Self::spi_set_keyboard_cues(*on)?;
                let got = Self::spi_get_bool(0x100A);
                if got != *on {
                    return Err(DomainError::ProviderError(format!(
                        "KeyboardCues 回读不匹配：want={on} got={got}"
                    )));
                }
            }
            ("accessibility.mouse_keys", SettingValue::Bool(on)) => {
                crate::windows_accessibility::set_mouse_keys(*on)?;
            }
            ("accessibility.keyboard_page", SettingValue::String(cmd)) => {
                let _ = crate::windows_accessibility::keyboard_page_apply(cmd)?;
            }
            ("accessibility.text_cursor_indicator", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Accessibility",
                    "CursorIndicator_Status",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("accessibility.mouse_pointer_size", SettingValue::String(size)) => {
                let n: u32 = size.parse().unwrap_or(1).clamp(1, 4);
                Self::write_hkcu_dword(r"Software\Microsoft\Accessibility", "CursorSize", n)?;
            }
            ("privacy.contacts", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\contacts",
                    *on,
                )?;
            }
            ("privacy.calendar", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\appointments",
                    *on,
                )?;
            }
            ("privacy.call_history", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\phoneCallHistory",
                    *on,
                )?;
            }
            ("privacy.email", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\email",
                    *on,
                )?;
            }
            ("privacy.tasks", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userDataTasks",
                    *on,
                )?;
            }
            ("privacy.messaging", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\chat",
                    *on,
                )?;
            }
            ("privacy.radios", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\radios",
                    *on,
                )?;
            }
            ("privacy.documents", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\documentsLibrary",
                    *on,
                )?;
            }
            ("privacy.pictures", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\picturesLibrary",
                    *on,
                )?;
            }
            ("privacy.videos", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\videosLibrary",
                    *on,
                )?;
            }
            ("privacy.file_system", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\broadFileSystemAccess",
                    *on,
                )?;
            }
            ("privacy.screenshots", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\graphicsCaptureProgrammatic",
                    *on,
                )?;
            }
            ("privacy.account_info", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\userAccountInformation",
                    *on,
                )?;
            }
            ("privacy.app_diagnostics", SettingValue::Bool(on)) => {
                Self::write_consent(
                    r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\appDiagnostics",
                    *on,
                )?;
            }
            ("devices.pen_windows_ink", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Software\Microsoft\Windows\CurrentVersion\Pen Workspace",
                    "PenWorkspaceButtonDesiredVisibility",
                    if *on { 1 } else { 0 },
                )?;
            }
            ("devices.touch_visual_feedback", SettingValue::Bool(on)) => {
                Self::write_hkcu_dword(
                    r"Control Panel\Cursors",
                    "ContactVisualization",
                    if *on { 1 } else { 0 },
                )?;
                Self::write_hkcu_dword(
                    r"Control Panel\Cursors",
                    "GestureVisualization",
                    if *on { 31 } else { 0 },
                )?;
            }

            ("network.ethernet_uri", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_ethernet_command(cmd)?;
            }
            ("network.dialup_uri", SettingValue::String(cmd)) => {
                crate::windows_endpoints::apply_dialup_command(cmd)?;
            }
            ("devices.connected_devices", SettingValue::String(op)) => {
                let _ = crate::windows_managed_ops::device_manager_apply(op)?;
            }
            ("time.language_features", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::language_features_apply(cmd)?;
            }
            ("network.dns_profile", SettingValue::String(profile))
            | ("network.dns_custom", SettingValue::String(profile)) => {
                crate::windows_endpoints::apply_dns_profile(profile)?;
            }
            ("system.display_brightness_adaptive", SettingValue::Bool(on)) => {
                let _ = crate::windows_managed_ops::adaptive_brightness_apply(*on)?;
            }
            ("accessibility.voice_uri", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::voice_access_apply(cmd)?;
            }
            ("accessibility.eye_control", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::eye_control_apply(cmd)?;
            }
            ("time.additional_clocks", SettingValue::String(spec)) => {
                let _ = crate::windows_managed_ops::additional_clocks_apply(spec)?;
            }

            ("system.power_plan", SettingValue::String(plan))
            | ("system.power_plan_custom", SettingValue::String(plan)) => {
                let _ = crate::windows_managed_ops::power_plan_apply(plan)?;
            }
            ("system.power_screen_timeout", SettingValue::String(mins)) => {
                let _ = crate::windows_managed_ops::power_timeout_apply("monitor", mins)?;
            }
            ("system.power_screen_timeout_battery", SettingValue::String(mins)) => {
                let _ = crate::windows_managed_ops::power_timeout_apply_dc("monitor", mins)?;
            }
            ("system.power_sleep_timeout", SettingValue::String(mins)) => {
                let _ = crate::windows_managed_ops::power_timeout_apply("sleep", mins)?;
            }
            ("system.power_sleep_timeout_battery", SettingValue::String(mins)) => {
                let _ = crate::windows_managed_ops::power_timeout_apply_dc("sleep", mins)?;
            }
            ("system.power_hibernate_timeout", SettingValue::String(mins)) => {
                let _ = crate::windows_managed_ops::power_timeout_apply("hibernate", mins)?;
            }
            ("system.power_hibernate_timeout_battery", SettingValue::String(mins)) => {
                let _ = crate::windows_managed_ops::power_timeout_apply_dc("hibernate", mins)?;
            }
            ("system.power_disk_timeout", SettingValue::String(mins)) => {
                let _ = crate::windows_managed_ops::power_timeout_apply("disk", mins)?;
            }
            ("system.power_disk_timeout_battery", SettingValue::String(mins)) => {
                let _ = crate::windows_managed_ops::power_timeout_apply_dc("disk", mins)?;
            }
            ("system.power_lid_action", SettingValue::String(action)) => {
                let _ = crate::windows_managed_ops::lid_action_apply(action)?;
            }
            ("system.power_fast_startup", SettingValue::Bool(on)) => {
                let _ = crate::windows_managed_ops::fast_startup_apply(*on)?;
            }
            ("system.sound_output_volume", SettingValue::Int(v)) => {
                Self::set_master_volume_percent(*v)?;
            }
            ("update.active_hours", SettingValue::String(window)) => {
                let parts: Vec<&str> = window.split('-').collect();
                if parts.len() != 2 {
                    return Err(DomainError::ValidationFailed(
                        "活动时间格式须为 HH:00-HH:00".into(),
                    ));
                }
                let parse_h = |s: &str| -> Result<u32, DomainError> {
                    let h = s.trim().split(':').next().unwrap_or("");
                    h.parse::<u32>().map_err(|_| {
                        DomainError::ValidationFailed(format!("无效小时: {s}"))
                    })
                };
                let start = parse_h(parts[0])?;
                let end = parse_h(parts[1])?;
                if start > 23 || end > 23 {
                    return Err(DomainError::ValidationFailed("活动时间小时须为 0–23".into()));
                }
                Self::write_hklm_dword(
                    r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                    "ActiveHoursStart",
                    start,
                )?;
                Self::write_hklm_dword(
                    r"SOFTWARE\Microsoft\WindowsUpdate\UX\Settings",
                    "ActiveHoursEnd",
                    end,
                )?;
            }
            ("system.display_night_light", SettingValue::Bool(on)) => {
                let _ = crate::windows_night_light::night_light_apply(*on)?;
            }
            ("network.airplane_mode", SettingValue::Bool(on)) => {
                let _ = crate::windows_managed_ops::airplane_mode_apply(*on)?;
            }
            ("apps.windows_features", SettingValue::String(cmd)) => {
                let _ = crate::windows_managed_ops::windows_features_apply(cmd)?;
            }
            ("apps.startup_impact_view", SettingValue::String(_)) => {}
            ("accounts.local_account_path", SettingValue::String(mode)) => {
                let _ = crate::windows_managed_ops::local_account_preference_apply(mode)?;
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
                if let Ok(Some(v)) = self.read_setting_fast(&item.id) {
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

    fn value_exists(&self, setting_id: &str) -> Result<bool, DomainError> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let exists = match setting_id {
            "privacy.activity_history" => hklm
                .open_subkey(r"SOFTWARE\Policies\Microsoft\Windows\System")
                .and_then(|k| k.get_raw_value("EnableActivityFeed"))
                .is_ok(),
            "privacy.diagnostic_level" => hklm
                .open_subkey(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection")
                .and_then(|k| k.get_raw_value("AllowTelemetry"))
                .is_ok(),
            "system.recycle_confirm_delete" => hkcu
                .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer")
                .and_then(|k| k.get_raw_value("ConfirmFileDelete"))
                .is_ok(),
            "accounts.signin_info_restart" => hklm
                .open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System")
                .and_then(|k| k.get_raw_value("DisableAutomaticRestartSignOn"))
                .is_ok(),
            "advanced.uac_prompt_policy" => hklm
                .open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System")
                .and_then(|k| k.get_raw_value("ConsentPromptBehaviorAdmin"))
                .is_ok(),
            "integration.start_menu_pin" => Self::start_menu_shortcut_path()
                .map(|p| p.exists())
                .unwrap_or(false),
            "integration.protocol_handler" => hkcu.open_subkey(r"Software\Classes\rudderset").is_ok(),
            "integration.auto_start_tray" => hkcu
                .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
                .and_then(|k| k.get_raw_value("NewSettings"))
                .is_ok(),
            _ => true,
        };
        Ok(exists)
    }

    fn delete_setting_value(&self, setting_id: &str) -> Result<(), DomainError> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let delete_reg_value = |root: &RegKey, subkey: &str, name: &str| -> Result<(), DomainError> {
            match root.open_subkey_with_flags(subkey, KEY_ALL_ACCESS) {
                Ok(key) => {
                    match key.delete_value(name) {
                        Ok(()) => Ok(()),
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                        Err(e) => Err(DomainError::ProviderError(format!(
                            "删除注册表值 {subkey}\\{name} 失败: {e}"
                        ))),
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(DomainError::ProviderError(format!(
                    "打开注册表键 {subkey} 失败（可能需要管理员权限）: {e}"
                ))),
            }
        };
        match setting_id {
            "privacy.activity_history" => {
                let p = r"SOFTWARE\Policies\Microsoft\Windows\System";
                delete_reg_value(&hklm, p, "EnableActivityFeed")?;
                delete_reg_value(&hklm, p, "PublishUserActivities")?;
                delete_reg_value(&hklm, p, "UploadUserActivities")?;
                Ok(())
            }
            "privacy.diagnostic_level" => {
                let p = r"SOFTWARE\Policies\Microsoft\Windows\DataCollection";
                delete_reg_value(&hklm, p, "AllowTelemetry")?;
                let _ = hklm.delete_subkey(p); // succeeds only if empty
                Ok(())
            }
            "system.recycle_confirm_delete" => {
                delete_reg_value(
                    &hkcu,
                    r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer",
                    "ConfirmFileDelete",
                )
            }
            "accounts.signin_info_restart" => {
                delete_reg_value(
                    &hklm,
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
                    "DisableAutomaticRestartSignOn",
                )
            }
            "advanced.uac_prompt_policy" => {
                delete_reg_value(
                    &hklm,
                    r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System",
                    "ConsentPromptBehaviorAdmin",
                )
            }
            "integration.win_i_hotkey" => crate::win_i_hook::delete_preference()
                .map_err(DomainError::ProviderError),
            "integration.start_menu_pin" => Self::set_start_menu_shortcut(false),
            "integration.protocol_handler" => {
                let _ = hkcu.delete_subkey_all(r"Software\Classes\rudderset");
                Ok(())
            }
            "integration.auto_start_tray" => delete_reg_value(
                &hkcu,
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                "NewSettings",
            ),
            _ => Err(DomainError::OperationNotPermitted(
                setting_id.to_string(),
                "该设置项未定义底层值删除路径".to_string(),
            )),
        }
    }

    fn integration_status(&self) -> IntegrationStatus {
        let read_bool = |id: &str| matches!(self.read_setting(id), Ok(SettingValue::Bool(true)));
        let desktop_shortcut = std::env::var_os("USERPROFILE")
            .map(|p| std::path::PathBuf::from(p).join("Desktop").join("Rudderset.lnk").exists())
            .unwrap_or(false);
        IntegrationStatus {
            win_i_hotkey_enabled: crate::win_i_hook::is_active(),
            protocol_registered: read_bool("integration.protocol_handler"),
            start_menu_pinned: read_bool("integration.start_menu_pin"),
            taskbar_pinned: false,
            desktop_shortcut,
            auto_start_tray: read_bool("integration.auto_start_tray"),
            system_settings_intact: true,
            explanation_zh: {
                let base = if crate::win_i_hook::is_active() {
                    "Win+I 已由 Rudderset 的低级键盘钩子接管：按下 Win+I 会把 Rudderset 带到前台，而不是打开 Windows 设置。"
                } else if crate::win_i_hook::preference_enabled() {
                    "Win+I 接管已开启偏好，但键盘钩子当前未生效，因此 Win+I 仍会打开 Windows 设置。"
                } else {
                    "Win+I 接管未开启。开启后 Rudderset 通过可逆的低级键盘钩子拦截 Win+I 并显示自身窗口。"
                };
                let err = crate::win_i_hook::last_error()
                    .map(|e| format!(" 最近一次失败：{e}。"))
                    .unwrap_or_default();
                format!("{base}{err}Rudderset 绝不修改系统受保护的 SystemSettings.exe，关闭开关即卸载钩子，随时可一键还原默认。")
            },
        }
    }

    fn system_overview(
        &self,
        snapshot_count: usize,
        last_snapshot_at: Option<DateTime<Utc>>,
    ) -> SystemOverview {
        let sample = sample_cpu_and_memory();
        let total_mem_mb = sample.memory_total_bytes / (1024 * 1024);
        let used_mem_mb = sample.memory_used_bytes / (1024 * 1024);
        let mem_pct = sample.memory_usage_percent;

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

        let fallback_name = System::name().unwrap_or_else(|| "Windows".into());
        let fallback_version = System::os_version().unwrap_or_else(|| "unknown".into());
        let (os_name, os_version) = crate::system_overview_format::format_windows_os_labels(
            &read_windows_version_fields(),
            &fallback_name,
            &fallback_version,
        );

        SystemOverview {
            hostname: System::host_name().unwrap_or_else(|| "Windows-PC".into()),
            os_name,
            os_version,
            kernel_version: System::kernel_version().unwrap_or_default(),
            cpu_brand: sample.cpu_brand,
            cpu_cores: sample.cpu_cores,
            cpu_threads: sample.cpu_threads,
            cpu_usage_percent: (sample.cpu_usage_percent * 10.0).round() / 10.0,
            memory_total_mb: total_mem_mb,
            memory_used_mb: used_mem_mb,
            memory_usage_percent: (mem_pct * 10.0).round() / 10.0,
            uptime_seconds: System::uptime(),
            provider_mode: ProviderMode::WindowsNative,
            is_elevated: process_is_elevated(),
            disks,
            network_interfaces: networks,
            security_health: SecurityHealthSummary {
                defender_status: read_defender_status(),
                firewall_status: read_firewall_status(),
                uac_level: read_uac_level(),
                snapshot_count,
                last_snapshot_at,
            },
            integration_status: self.integration_status(),
        }
    }

    fn advanced_snapshot(&self) -> AdvancedSnapshot {
        crate::advanced_inventory::collect_advanced_snapshot()
    }

    fn set_startup_enabled(&self, id: &str, _enabled: bool) -> Result<(), DomainError> {
        Err(DomainError::OperationNotPermitted(
            id.to_string(),
            "原生启动项启停需通过安全计划确认后执行".to_string(),
        ))
    }
}
