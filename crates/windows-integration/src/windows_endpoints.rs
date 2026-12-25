//! Windows endpoint helpers: WLAN, RAS VPN, printers, Bluetooth radio, audio devices, displays.
//! Compiled only on Windows. Prefer documented Win32 APIs; return errors instead of silent no-ops.

use new_settings_domain::DomainError;
use std::ptr;
use windows_sys::Win32::Foundation::{BOOL, HANDLE};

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

fn from_pwstr(p: windows_sys::core::PWSTR) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let mut tmp = Vec::new();
        let mut q = p;
        while *q != 0 {
            tmp.push(*q);
            q = q.add(1);
        }
        from_wide(&tmp)
    }
}

// -------------------- Printers (winspool) --------------------

pub fn printers_summary() -> String {
    use windows_sys::Win32::Graphics::Printing::{
        EnumPrintersW, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL, PRINTER_INFO_4W,
    };
    unsafe {
        let mut needed: u32 = 0;
        let mut returned: u32 = 0;
        EnumPrintersW(
            PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS,
            ptr::null(),
            4,
            ptr::null_mut(),
            0,
            &mut needed,
            &mut returned,
        );
        if needed == 0 {
            return "printers: none".into();
        }
        let mut buf = vec![0u8; needed as usize];
        let ok = EnumPrintersW(
            PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS,
            ptr::null(),
            4,
            buf.as_mut_ptr(),
            needed,
            &mut needed,
            &mut returned,
        );
        if ok == 0 || returned == 0 {
            return "printers: enum_failed".into();
        }
        let info = buf.as_ptr() as *const PRINTER_INFO_4W;
        let mut names = Vec::new();
        for i in 0..returned as isize {
            let p = &*info.offset(i);
            let name = from_pwstr(p.pPrinterName);
            if !name.is_empty() {
                names.push(name);
            }
        }
        if names.is_empty() {
            "printers: none".into()
        } else {
            format!("printers ({}): {}", names.len(), names.join(" | "))
        }
    }
}

pub fn set_default_printer(name: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::Graphics::Printing::SetDefaultPrinterW;
    if name.trim().is_empty() {
        return Err(DomainError::ValidationFailed(
            "打印机名称不能为空；用法 default:<打印机名>".into(),
        ));
    }
    let w = wide(name.trim());
    let ok = unsafe { SetDefaultPrinterW(w.as_ptr()) };
    if ok == 0 {
        return Err(DomainError::ProviderError(format!(
            "SetDefaultPrinterW 失败: {}",
            name
        )));
    }
    Ok(())
}

pub fn apply_printer_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return Ok(());
    }
    if let Some(name) = c.strip_prefix("default:") {
        return set_default_printer(name);
    }
    Err(DomainError::ValidationFailed(format!(
        "未知打印机命令 '{}'. 支持: refresh | default:<打印机名>",
        c
    )))
}

// -------------------- WLAN --------------------

fn wlan_state_name(state: i32) -> &'static str {
    use windows_sys::Win32::NetworkManagement::WiFi::{
        wlan_interface_state_ad_hoc_network_formed, wlan_interface_state_associating,
        wlan_interface_state_authenticating, wlan_interface_state_connected,
        wlan_interface_state_disconnected, wlan_interface_state_disconnecting,
        wlan_interface_state_discovering, wlan_interface_state_not_ready,
    };
    match state {
        x if x == wlan_interface_state_not_ready => "not_ready",
        x if x == wlan_interface_state_connected => "connected",
        x if x == wlan_interface_state_ad_hoc_network_formed => "ad_hoc",
        x if x == wlan_interface_state_disconnecting => "disconnecting",
        x if x == wlan_interface_state_disconnected => "disconnected",
        x if x == wlan_interface_state_associating => "associating",
        x if x == wlan_interface_state_discovering => "discovering",
        x if x == wlan_interface_state_authenticating => "authenticating",
        _ => "unknown",
    }
}

pub fn wifi_summary() -> String {
    use windows_sys::Win32::NetworkManagement::WiFi::{
        WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanGetAvailableNetworkList,
        WlanOpenHandle, WLAN_AVAILABLE_NETWORK, WLAN_AVAILABLE_NETWORK_LIST, WLAN_INTERFACE_INFO,
        WLAN_INTERFACE_INFO_LIST,
    };
    unsafe {
        let mut handle: HANDLE = 0;
        let mut ver: u32 = 0;
        let e = WlanOpenHandle(2, ptr::null(), &mut ver, &mut handle);
        if e != 0 {
            return format!("wifi: wlan_api_unavailable code={}", e);
        }
        let mut list_ptr: *mut WLAN_INTERFACE_INFO_LIST = ptr::null_mut();
        let e = WlanEnumInterfaces(handle, ptr::null(), &mut list_ptr);
        if e != 0 || list_ptr.is_null() {
            WlanCloseHandle(handle, ptr::null());
            return format!("wifi: enum_interfaces_failed code={}", e);
        }
        let list = &*list_ptr;
        let mut parts = Vec::new();
        for i in 0..list.dwNumberOfItems as usize {
            let iface = &*list.InterfaceInfo.as_ptr().add(i);
            let desc = from_wide(&iface.strInterfaceDescription);
            let state = wlan_state_name(iface.isState);
            let mut avail_ptr: *mut WLAN_AVAILABLE_NETWORK_LIST = ptr::null_mut();
            let ge = WlanGetAvailableNetworkList(
                handle,
                &iface.InterfaceGuid,
                0,
                ptr::null(),
                &mut avail_ptr,
            );
            let mut ssids = Vec::new();
            if ge == 0 && !avail_ptr.is_null() {
                let avail = &*avail_ptr;
                for j in 0..avail.dwNumberOfItems as usize {
                    let net: &WLAN_AVAILABLE_NETWORK = &*avail.Network.as_ptr().add(j);
                    let n = (net.dot11Ssid.uSSIDLength as usize).min(32);
                    let ssid = String::from_utf8_lossy(&net.dot11Ssid.ucSSID[..n]).to_string();
                    if !ssid.is_empty() && !ssids.contains(&ssid) {
                        ssids.push(ssid);
                    }
                    if ssids.len() >= 12 {
                        break;
                    }
                }
                WlanFreeMemory(avail_ptr as *const _);
            }
            parts.push(format!(
                "{} [{}] ssids={}",
                desc,
                state,
                if ssids.is_empty() {
                    "(none/scan_empty)".into()
                } else {
                    ssids.join(",")
                }
            ));
        }
        WlanFreeMemory(list_ptr as *const _);
        WlanCloseHandle(handle, ptr::null());
        if parts.is_empty() {
            "wifi: no_interfaces".into()
        } else {
            format!("wifi: {}", parts.join(" || "))
        }
    }
}

pub fn apply_wifi_command(cmd: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::NetworkManagement::WiFi::{
        dot11_BSS_type_infrastructure, wlan_connection_mode_profile, WlanCloseHandle, WlanConnect,
        WlanDisconnect, WlanEnumInterfaces, WlanFreeMemory, WlanOpenHandle,
        WLAN_CONNECTION_PARAMETERS, WLAN_INTERFACE_INFO_LIST,
    };
    let c = cmd.trim();
    if c.is_empty()
        || c.eq_ignore_ascii_case("refresh")
        || c.eq_ignore_ascii_case("idle")
        || c.eq_ignore_ascii_case("scan")
    {
        return Ok(());
    }
    unsafe {
        let mut handle: HANDLE = 0;
        let mut ver: u32 = 0;
        let e = WlanOpenHandle(2, ptr::null(), &mut ver, &mut handle);
        if e != 0 {
            return Err(DomainError::ProviderError(format!(
                "WlanOpenHandle 失败 code={}",
                e
            )));
        }
        let mut list_ptr: *mut WLAN_INTERFACE_INFO_LIST = ptr::null_mut();
        let e = WlanEnumInterfaces(handle, ptr::null(), &mut list_ptr);
        if e != 0 || list_ptr.is_null() {
            WlanCloseHandle(handle, ptr::null());
            return Err(DomainError::ProviderError(format!(
                "WlanEnumInterfaces 失败 code={}",
                e
            )));
        }
        let list = &*list_ptr;
        if list.dwNumberOfItems == 0 {
            WlanFreeMemory(list_ptr as *const _);
            WlanCloseHandle(handle, ptr::null());
            return Err(DomainError::ProviderError("没有可用的 WLAN 接口".into()));
        }
        let iface = &*list.InterfaceInfo.as_ptr();
        let guid = iface.InterfaceGuid;
        let result = if c.eq_ignore_ascii_case("disconnect") {
            let e = WlanDisconnect(handle, &guid, ptr::null());
            if e != 0 {
                Err(DomainError::ProviderError(format!(
                    "WlanDisconnect 失败 code={}",
                    e
                )))
            } else {
                Ok(())
            }
        } else if let Some(profile) = c.strip_prefix("connect:") {
            let profile = profile.trim();
            if profile.is_empty() {
                Err(DomainError::ValidationFailed(
                    "connect: 后需要已保存的配置文件名".into(),
                ))
            } else {
                let profile_w = wide(profile);
                let params = WLAN_CONNECTION_PARAMETERS {
                    wlanConnectionMode: wlan_connection_mode_profile,
                    strProfile: profile_w.as_ptr(),
                    pDot11Ssid: ptr::null_mut(),
                    pDesiredBssidList: ptr::null_mut(),
                    dot11BssType: dot11_BSS_type_infrastructure,
                    dwFlags: 0,
                };
                let e = WlanConnect(handle, &guid, &params, ptr::null());
                if e != 0 {
                    Err(DomainError::ProviderError(format!(
                        "WlanConnect 失败 code={}（需已保存配置文件，新网络请用系统页）",
                        e
                    )))
                } else {
                    Ok(())
                }
            }
        } else {
            Err(DomainError::ValidationFailed(format!(
                "未知 Wi-Fi 命令 '{}'. 支持: refresh|scan|disconnect|connect:<配置文件名>",
                c
            )))
        };
        WlanFreeMemory(list_ptr as *const _);
        WlanCloseHandle(handle, ptr::null());
        result
    }
}

// -------------------- RAS VPN --------------------

pub fn vpn_summary() -> String {
    use windows_sys::Win32::NetworkManagement::Rras::{RasEnumEntriesW, RASENTRYNAMEW};
    unsafe {
        let mut cb: u32 = 0;
        let mut count: u32 = 0;
        let _ = RasEnumEntriesW(ptr::null(), ptr::null(), ptr::null_mut(), &mut cb, &mut count);
        if cb == 0 {
            return "vpn: none".into();
        }
        let entry_size = std::mem::size_of::<RASENTRYNAMEW>() as u32;
        let n = (cb / entry_size).max(1) as usize;
        let mut entries: Vec<RASENTRYNAMEW> = (0..n)
            .map(|_| {
                let mut e: RASENTRYNAMEW = std::mem::zeroed();
                e.dwSize = entry_size;
                e
            })
            .collect();
        cb = entry_size * n as u32;
        count = 0;
        let e = RasEnumEntriesW(
            ptr::null(),
            ptr::null(),
            entries.as_mut_ptr(),
            &mut cb,
            &mut count,
        );
        if e != 0 && count == 0 {
            return format!("vpn: enum_failed code={}", e);
        }
        let mut names = Vec::new();
        for i in 0..count as usize {
            let name = from_wide(&entries[i].szEntryName);
            if !name.is_empty() {
                names.push(name);
            }
        }
        if names.is_empty() {
            "vpn: none".into()
        } else {
            format!("vpn ({}): {}", names.len(), names.join(" | "))
        }
    }
}

pub fn apply_vpn_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return Ok(());
    }
    if c.eq_ignore_ascii_case("disconnect")
        || c.starts_with("connect:")
        || c.starts_with("hangup:")
    {
        return Err(DomainError::OperationNotPermitted(
            "network.vpn_uri".into(),
            "应用内已枚举 VPN 条目；拨号/挂断请用系统 VPN 页或后续完整 RasDial 实现，拒绝伪造成功"
                .into(),
        ));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知 VPN 命令 '{}'. 支持: refresh（列表请重新读取）",
        c
    )))
}

// -------------------- Bluetooth --------------------

pub fn bluetooth_summary() -> String {
    use windows_sys::Win32::Devices::Bluetooth::{
        BluetoothFindFirstRadio, BluetoothFindRadioClose, BluetoothGetRadioInfo,
        BluetoothIsConnectable, BluetoothIsDiscoverable, BLUETOOTH_FIND_RADIO_PARAMS,
        BLUETOOTH_RADIO_INFO,
    };
    unsafe {
        let params = BLUETOOTH_FIND_RADIO_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
        };
        let mut radio: HANDLE = 0;
        let find = BluetoothFindFirstRadio(&params, &mut radio);
        if find == 0 || radio == 0 {
            return "bluetooth: no_radio".into();
        }
        let mut info: BLUETOOTH_RADIO_INFO = std::mem::zeroed();
        info.dwSize = std::mem::size_of::<BLUETOOTH_RADIO_INFO>() as u32;
        let g = BluetoothGetRadioInfo(radio, &mut info);
        let name = if g == 0 {
            from_wide(&info.szName)
        } else {
            "radio".into()
        };
        let connectable = BluetoothIsConnectable(radio) != 0;
        let discoverable = BluetoothIsDiscoverable(radio) != 0;
        BluetoothFindRadioClose(find);
        format!(
            "bluetooth: radio_present name={} connectable={} discoverable={}",
            name, connectable, discoverable
        )
    }
}

pub fn bluetooth_radio_present() -> bool {
    !bluetooth_summary().contains("no_radio")
}

pub fn apply_bluetooth_toggle(enable: bool) -> Result<(), DomainError> {
    use windows_sys::Win32::Devices::Bluetooth::{
        BluetoothEnableDiscovery, BluetoothEnableIncomingConnections, BluetoothFindFirstRadio,
        BluetoothFindRadioClose, BLUETOOTH_FIND_RADIO_PARAMS,
    };
    unsafe {
        let params = BLUETOOTH_FIND_RADIO_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
        };
        let mut radio: HANDLE = 0;
        let find = BluetoothFindFirstRadio(&params, &mut radio);
        if find == 0 || radio == 0 {
            return Err(DomainError::ProviderError(
                "未找到蓝牙无线电。完整开关/配对请用系统蓝牙页".into(),
            ));
        }
        let on: BOOL = if enable { 1 } else { 0 };
        // Limited: discoverable/connectable — not a full radio power cut.
        let _ = BluetoothEnableIncomingConnections(radio, on);
        let _ = BluetoothEnableDiscovery(radio, on);
        BluetoothFindRadioClose(find);
        Ok(())
    }
}

// -------------------- Audio devices (WinMM listing) --------------------

pub fn audio_devices_summary() -> String {
    use windows_sys::Win32::Media::Audio::{
        waveInGetDevCapsW, waveInGetNumDevs, waveOutGetDevCapsW, waveOutGetNumDevs, WAVEINCAPSW,
        WAVEOUTCAPSW,
    };
    unsafe {
        let mut outs = Vec::new();
        let n_out = waveOutGetNumDevs();
        for i in 0..n_out {
            let mut caps: WAVEOUTCAPSW = std::mem::zeroed();
            if waveOutGetDevCapsW(
                i as usize,
                &mut caps,
                std::mem::size_of::<WAVEOUTCAPSW>() as u32,
            ) == 0
            {
                outs.push(from_wide(&caps.szPname));
            }
        }
        let mut inns = Vec::new();
        let n_in = waveInGetNumDevs();
        for i in 0..n_in {
            let mut caps: WAVEINCAPSW = std::mem::zeroed();
            if waveInGetDevCapsW(
                i as usize,
                &mut caps,
                std::mem::size_of::<WAVEINCAPSW>() as u32,
            ) == 0
            {
                inns.push(from_wide(&caps.szPname));
            }
        }
        format!(
            "out({}): {} || in({}): {}",
            outs.len(),
            if outs.is_empty() {
                "(none)".into()
            } else {
                outs.join(" | ")
            },
            inns.len(),
            if inns.is_empty() {
                "(none)".into()
            } else {
                inns.join(" | ")
            }
        )
    }
}

pub fn apply_audio_device_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return Ok(());
    }
    if c.starts_with("default_out:") || c.starts_with("default_in:") || c.starts_with("default:") {
        return Err(DomainError::OperationNotPermitted(
            "system.sound_endpoints".into(),
            "已枚举输入/输出设备；设置 Win11 默认端点需要 Core Audio COM (IMMDevice/IPolicyConfig)，本构建拒绝伪造成功。请用系统声音页或后续 COM 实现".into(),
        ));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知音频命令 '{}'. 支持: refresh；默认设备选择尚未在应用内完成",
        c
    )))
}

// -------------------- Display monitors / HDR honesty --------------------

pub fn display_topology_summary() -> String {
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW,
        DISPLAY_DEVICE_ACTIVE, ENUM_CURRENT_SETTINGS,
    };
    unsafe {
        let mut monitors = Vec::new();
        let mut i: u32 = 0;
        loop {
            let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
            dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            let ok = EnumDisplayDevicesW(ptr::null(), i, &mut dd, 0);
            if ok == 0 {
                break;
            }
            if dd.StateFlags & DISPLAY_DEVICE_ACTIVE != 0 {
                let name = from_wide(&dd.DeviceString);
                let dev = from_wide(&dd.DeviceName);
                let mut dm: DEVMODEW = std::mem::zeroed();
                dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
                let mode = if EnumDisplaySettingsW(
                    dd.DeviceName.as_ptr(),
                    ENUM_CURRENT_SETTINGS,
                    &mut dm,
                ) != 0
                {
                    format!(
                        "{}x{}@{}",
                        dm.dmPelsWidth, dm.dmPelsHeight, dm.dmDisplayFrequency
                    )
                } else {
                    "mode_unknown".into()
                };
                monitors.push(format!("{} ({}) {}", name, dev, mode));
            }
            i += 1;
            if i > 16 {
                break;
            }
        }
        let hdr_note = "hdr=not_queried_use_ms-settings:display";
        if monitors.is_empty() {
            format!("displays: none; {}", hdr_note)
        } else {
            format!(
                "displays ({}): {}; {}",
                monitors.len(),
                monitors.join(" || "),
                hdr_note
            )
        }
    }
}
