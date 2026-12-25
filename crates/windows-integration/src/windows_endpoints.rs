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

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn copy_to_fixed(dst: &mut [u16], src: &str) {
    let w: Vec<u16> = src.encode_utf16().collect();
    let n = w.len().min(dst.len().saturating_sub(1));
    dst[..n].copy_from_slice(&w[..n]);
    if n < dst.len() {
        dst[n] = 0;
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
            format!("printers ({}): {}", names.len(), names.join("||"))
        }
    }
}

pub fn set_default_printer(name: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::Graphics::Printing::SetDefaultPrinterW;
    if name.trim().is_empty() {
        return Err(DomainError::ValidationFailed("打印机名称不能为空".into()));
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
        WlanGetProfileList, WlanOpenHandle, WLAN_AVAILABLE_NETWORK, WLAN_AVAILABLE_NETWORK_LIST,
        WLAN_INTERFACE_INFO_LIST, WLAN_PROFILE_INFO_LIST,
    };
    unsafe {
        let mut handle: HANDLE = ptr::null_mut();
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

            let mut ssids = Vec::new();
            let mut avail_ptr: *mut WLAN_AVAILABLE_NETWORK_LIST = ptr::null_mut();
            let ge = WlanGetAvailableNetworkList(
                handle,
                &iface.InterfaceGuid,
                0,
                ptr::null(),
                &mut avail_ptr,
            );
            if ge == 0 && !avail_ptr.is_null() {
                let avail = &*avail_ptr;
                for j in 0..avail.dwNumberOfItems as usize {
                    let net: &WLAN_AVAILABLE_NETWORK = &*avail.Network.as_ptr().add(j);
                    let n = (net.dot11Ssid.uSSIDLength as usize).min(32);
                    let ssid = String::from_utf8_lossy(&net.dot11Ssid.ucSSID[..n]).to_string();
                    if !ssid.is_empty() && !ssids.contains(&ssid) {
                        ssids.push(ssid);
                    }
                    if ssids.len() >= 24 {
                        break;
                    }
                }
                WlanFreeMemory(avail_ptr as *const _);
            }

            let mut profiles = Vec::new();
            let mut prof_ptr: *mut WLAN_PROFILE_INFO_LIST = ptr::null_mut();
            let pe = WlanGetProfileList(handle, &iface.InterfaceGuid, ptr::null(), &mut prof_ptr);
            if pe == 0 && !prof_ptr.is_null() {
                let plist = &*prof_ptr;
                for j in 0..plist.dwNumberOfItems as usize {
                    let p = &*plist.ProfileInfo.as_ptr().add(j);
                    let name = from_wide(&p.strProfileName);
                    if !name.is_empty() && !profiles.contains(&name) {
                        profiles.push(name);
                    }
                }
                WlanFreeMemory(prof_ptr as *const _);
            }

            parts.push(format!(
                "iface={} state={} ssids={} profiles={}",
                desc,
                state,
                if ssids.is_empty() {
                    "(none)".into()
                } else {
                    ssids.join("||")
                },
                if profiles.is_empty() {
                    "(none)".into()
                } else {
                    profiles.join("||")
                }
            ));
        }
        WlanFreeMemory(list_ptr as *const _);
        WlanCloseHandle(handle, ptr::null());
        if parts.is_empty() {
            "wifi: no_interfaces".into()
        } else {
            format!("wifi {}", parts.join(" ;; "))
        }
    }
}

fn wlan_open() -> Result<(HANDLE, windows_sys::core::GUID), DomainError> {
    use windows_sys::Win32::NetworkManagement::WiFi::{
        WlanCloseHandle, WlanEnumInterfaces, WlanFreeMemory, WlanOpenHandle,
        WLAN_INTERFACE_INFO_LIST,
    };
    unsafe {
        let mut handle: HANDLE = ptr::null_mut();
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
        WlanFreeMemory(list_ptr as *const _);
        Ok((handle, guid))
    }
}

fn build_wpa2_profile_xml(ssid: &str, password: &str) -> String {
    let s = xml_escape(ssid);
    let p = xml_escape(password);
    format!(
        r#"<?xml version="1.0"?>
<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">
        <name>{s}</name>
        <SSIDConfig>
                <SSID>
                        <name>{s}</name>
                </SSID>
        </SSIDConfig>
        <connectionType>ESS</connectionType>
        <connectionMode>auto</connectionMode>
        <MSM>
                <security>
                        <authEncryption>
                                <authentication>WPA2PSK</authentication>
                                <encryption>AES</encryption>
                                <useOneX>false</useOneX>
                        </authEncryption>
                        <sharedKey>
                                <keyType>passPhrase</keyType>
                                <protected>false</protected>
                                <keyMaterial>{p}</keyMaterial>
                        </sharedKey>
                </security>
        </MSM>
</WLANProfile>"#
    )
}

fn build_open_profile_xml(ssid: &str) -> String {
    let s = xml_escape(ssid);
    format!(
        r#"<?xml version="1.0"?>
<WLANProfile xmlns="http://www.microsoft.com/networking/WLAN/profile/v1">
        <name>{s}</name>
        <SSIDConfig>
                <SSID>
                        <name>{s}</name>
                </SSID>
        </SSIDConfig>
        <connectionType>ESS</connectionType>
        <connectionMode>manual</connectionMode>
        <MSM>
                <security>
                        <authEncryption>
                                <authentication>open</authentication>
                                <encryption>none</encryption>
                                <useOneX>false</useOneX>
                        </authEncryption>
                </security>
        </MSM>
</WLANProfile>"#
    )
}

fn split_join_payload(rest: &str) -> (&str, &str) {
    if let Some((a, b)) = rest.split_once('\u{1f}') {
        return (a.trim(), b);
    }
    if let Some((a, b)) = rest.split_once('\t') {
        return (a.trim(), b);
    }
    if let Some((a, b)) = rest.split_once('\n') {
        return (a.trim(), b.trim());
    }
    (rest.trim(), "")
}

fn wifi_join_new(ssid: &str, password: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::NetworkManagement::WiFi::{
        dot11_BSS_type_infrastructure, wlan_connection_mode_profile, WlanCloseHandle, WlanConnect,
        WlanSetProfile, WLAN_CONNECTION_PARAMETERS,
    };
    let ssid = ssid.trim();
    if ssid.is_empty() {
        return Err(DomainError::ValidationFailed("SSID 不能为空".into()));
    }
    if !password.is_empty() && (password.chars().count() < 8 || password.chars().count() > 63) {
        return Err(DomainError::ValidationFailed(
            "WPA2 密码长度需为 8–63 个字符".into(),
        ));
    }
    let xml = if password.is_empty() {
        build_open_profile_xml(ssid)
    } else {
        build_wpa2_profile_xml(ssid, password)
    };
    let (handle, guid) = wlan_open()?;
    unsafe {
        let xml_w = wide(&xml);
        let mut reason: u32 = 0;
        let e = WlanSetProfile(
            handle,
            &guid,
            0,
            xml_w.as_ptr(),
            ptr::null(),
            1,
            ptr::null(),
            &mut reason,
        );
        if e != 0 {
            WlanCloseHandle(handle, ptr::null());
            return Err(DomainError::ProviderError(format!(
                "WlanSetProfile 失败 code={} reason={}",
                e, reason
            )));
        }
        let profile_w = wide(ssid);
        let params = WLAN_CONNECTION_PARAMETERS {
            wlanConnectionMode: wlan_connection_mode_profile,
            strProfile: profile_w.as_ptr(),
            pDot11Ssid: ptr::null_mut(),
            pDesiredBssidList: ptr::null_mut(),
            dot11BssType: dot11_BSS_type_infrastructure,
            dwFlags: 0,
        };
        let e = WlanConnect(handle, &guid, &params, ptr::null());
        WlanCloseHandle(handle, ptr::null());
        if e != 0 {
            return Err(DomainError::ProviderError(format!(
                "WlanConnect 失败 code={}（配置已写入，可稍后重试连接）",
                e
            )));
        }
        Ok(())
    }
}

pub fn apply_wifi_command(cmd: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::NetworkManagement::WiFi::{
        dot11_BSS_type_infrastructure, wlan_connection_mode_profile, WlanCloseHandle, WlanConnect,
        WlanDisconnect, WLAN_CONNECTION_PARAMETERS,
    };
    let c = cmd.trim();
    if c.is_empty()
        || c.eq_ignore_ascii_case("refresh")
        || c.eq_ignore_ascii_case("idle")
        || c.eq_ignore_ascii_case("scan")
    {
        return Ok(());
    }
    if let Some(rest) = c.strip_prefix("join:") {
        let (ssid, pass) = split_join_payload(rest);
        return wifi_join_new(ssid, pass);
    }

    let (handle, guid) = wlan_open()?;
    unsafe {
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
                        "WlanConnect 失败 code={}",
                        e
                    )))
                } else {
                    Ok(())
                }
            }
        } else {
            Err(DomainError::ValidationFailed(format!(
                "未知 Wi-Fi 命令 '{}'",
                c
            )))
        };
        WlanCloseHandle(handle, ptr::null());
        result
    }
}

// -------------------- RAS VPN --------------------

pub fn vpn_summary() -> String {
    use windows_sys::Win32::NetworkManagement::Rras::{
        RasEnumConnectionsW, RasEnumEntriesW, RASCONNW, RASENTRYNAMEW,
    };
    unsafe {
        let mut cb: u32 = 0;
        let mut count: u32 = 0;
        let _ = RasEnumEntriesW(ptr::null(), ptr::null(), ptr::null_mut(), &mut cb, &mut count);
        let mut names = Vec::new();
        if cb > 0 {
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
            if e == 0 || count > 0 {
                for i in 0..count as usize {
                    let name = from_wide(&entries[i].szEntryName);
                    if !name.is_empty() {
                        names.push(name);
                    }
                }
            }
        }

        let mut active = Vec::new();
        let mut ccb: u32 = 0;
        let mut ccount: u32 = 0;
        let _ = RasEnumConnectionsW(ptr::null_mut(), &mut ccb, &mut ccount);
        if ccb > 0 {
            let sz = std::mem::size_of::<RASCONNW>() as u32;
            let n = (ccb / sz).max(1) as usize;
            let mut conns: Vec<RASCONNW> = (0..n)
                .map(|_| {
                    let mut c: RASCONNW = std::mem::zeroed();
                    c.dwSize = sz;
                    c
                })
                .collect();
            ccb = sz * n as u32;
            ccount = 0;
            let e = RasEnumConnectionsW(conns.as_mut_ptr(), &mut ccb, &mut ccount);
            if e == 0 || ccount > 0 {
                for i in 0..ccount as usize {
                    let name = from_wide(&conns[i].szEntryName);
                    if !name.is_empty() {
                        active.push(name);
                    }
                }
            }
        }

        format!(
            "vpn entries={} ; active={}",
            if names.is_empty() {
                "(none)".into()
            } else {
                names.join("||")
            },
            if active.is_empty() {
                "(none)".into()
            } else {
                active.join("||")
            }
        )
    }
}

fn vpn_connect(entry: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::NetworkManagement::Rras::{
        RasDialW, RasGetEntryDialParamsW, RASDIALPARAMSW,
    };
    let entry = entry.trim();
    if entry.is_empty() {
        return Err(DomainError::ValidationFailed("VPN 条目名不能为空".into()));
    }
    unsafe {
        let mut params: RASDIALPARAMSW = std::mem::zeroed();
        params.dwSize = std::mem::size_of::<RASDIALPARAMSW>() as u32;
        copy_to_fixed(&mut params.szEntryName, entry);
        let mut password_saved: BOOL = 0;
        let e = RasGetEntryDialParamsW(ptr::null(), &mut params, &mut password_saved);
        if e != 0 {
            // Still try dial with just the entry name — credentials may be stored elsewhere.
            copy_to_fixed(&mut params.szEntryName, entry);
        }
        let mut conn: windows_sys::Win32::NetworkManagement::Rras::HRASCONN = ptr::null_mut();
        let e = RasDialW(
            ptr::null(),
            ptr::null(),
            &params,
            0,
            ptr::null(),
            &mut conn,
        );
        if e != 0 {
            return Err(DomainError::ProviderError(format!(
                "RasDialW 失败 code={}（条目 '{}'）。若需交互式凭据，请用系统 VPN 页",
                e, entry
            )));
        }
        Ok(())
    }
}

fn vpn_hangup(entry: Option<&str>) -> Result<(), DomainError> {
    use windows_sys::Win32::NetworkManagement::Rras::{
        RasEnumConnectionsW, RasHangUpW, RASCONNW,
    };
    unsafe {
        let mut ccb: u32 = 0;
        let mut ccount: u32 = 0;
        let _ = RasEnumConnectionsW(ptr::null_mut(), &mut ccb, &mut ccount);
        if ccb == 0 {
            return Err(DomainError::ProviderError("当前没有活动的 VPN 连接".into()));
        }
        let sz = std::mem::size_of::<RASCONNW>() as u32;
        let n = (ccb / sz).max(1) as usize;
        let mut conns: Vec<RASCONNW> = (0..n)
            .map(|_| {
                let mut c: RASCONNW = std::mem::zeroed();
                c.dwSize = sz;
                c
            })
            .collect();
        ccb = sz * n as u32;
        ccount = 0;
        let e = RasEnumConnectionsW(conns.as_mut_ptr(), &mut ccb, &mut ccount);
        if e != 0 && ccount == 0 {
            return Err(DomainError::ProviderError(format!(
                "RasEnumConnectionsW 失败 code={}",
                e
            )));
        }
        let mut hung = 0u32;
        for i in 0..ccount as usize {
            let name = from_wide(&conns[i].szEntryName);
            let matched = match entry {
                None | Some("") => true,
                Some(want) => name.eq_ignore_ascii_case(want.trim()),
            };
            if matched {
                let he = RasHangUpW(conns[i].hrasconn);
                if he != 0 {
                    return Err(DomainError::ProviderError(format!(
                        "RasHangUpW 失败 code={} entry={}",
                        he, name
                    )));
                }
                hung += 1;
            }
        }
        if hung == 0 {
            return Err(DomainError::ValidationFailed(format!(
                "未找到要断开的 VPN 连接 '{}'",
                entry.unwrap_or("")
            )));
        }
        Ok(())
    }
}

pub fn apply_vpn_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return Ok(());
    }
    if c.eq_ignore_ascii_case("disconnect") {
        return vpn_hangup(None);
    }
    if let Some(name) = c.strip_prefix("hangup:") {
        return vpn_hangup(Some(name));
    }
    if let Some(name) = c.strip_prefix("connect:") {
        return vpn_connect(name);
    }
    Err(DomainError::ValidationFailed(format!(
        "未知 VPN 命令 '{}'",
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
        let mut radio: HANDLE = ptr::null_mut();
        let find = BluetoothFindFirstRadio(&params, &mut radio);
        if find.is_null() || radio.is_null() {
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
            "bluetooth: radio_present name={} connectable={} discoverable={} (not full radio power / pairing)",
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
        BluetoothFindRadioClose, BluetoothIsConnectable, BluetoothIsDiscoverable,
        BLUETOOTH_FIND_RADIO_PARAMS,
    };
    unsafe {
        let params = BLUETOOTH_FIND_RADIO_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
        };
        let mut radio: HANDLE = ptr::null_mut();
        let find = BluetoothFindFirstRadio(&params, &mut radio);
        if find.is_null() || radio.is_null() {
            return Err(DomainError::ProviderError(
                "未找到蓝牙无线电。完整电源开关/配对请用系统蓝牙页".into(),
            ));
        }
        let on: BOOL = if enable { 1 } else { 0 };
        let ok_in = BluetoothEnableIncomingConnections(radio, on);
        let ok_disc = BluetoothEnableDiscovery(radio, on);
        let connectable = BluetoothIsConnectable(radio) != 0;
        let discoverable = BluetoothIsDiscoverable(radio) != 0;
        BluetoothFindRadioClose(find);

        if ok_in == 0 || ok_disc == 0 {
            return Err(DomainError::ProviderError(format!(
                "蓝牙可发现/可连接切换 API 返回失败 (incoming={}, discovery={})。这不是完整无线电电源开关，配对请用系统页",
                ok_in, ok_disc
            )));
        }
        if enable && (!connectable || !discoverable) {
            return Err(DomainError::ProviderError(format!(
                "蓝牙 API 调用成功但状态未变为可连接/可发现 (connectable={connectable}, discoverable={discoverable})。完整电源/配对仍需系统蓝牙页"
            )));
        }
        if !enable && (connectable || discoverable) {
            return Err(DomainError::ProviderError(format!(
                "蓝牙 API 调用成功但状态仍为可连接/可发现 (connectable={connectable}, discoverable={discoverable})。完整关闭无线电请用系统蓝牙页"
            )));
        }
        Ok(())
    }
}

// -------------------- Audio devices --------------------

pub fn audio_devices_summary() -> String {
    // Prefer Core Audio COM enumeration (includes default markers). Fall back note if COM fails.
    let com = crate::windows_audio_com::audio_endpoints_summary();
    if com.starts_with("audio: com_unavailable") {
        // Fall back to WinMM names so UI still lists something.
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
                    let pname = caps.szPname; outs.push(from_wide(&pname));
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
                    let pname = caps.szPname; inns.push(from_wide(&pname));
                }
            }
            return format!(
                "audio out={} ; in={} ; note=winmm_fallback_default_set_needs_com ({})",
                if outs.is_empty() {
                    "(none)".into()
                } else {
                    outs.join("||")
                },
                if inns.is_empty() {
                    "(none)".into()
                } else {
                    inns.join("||")
                },
                com
            );
        }
    }
    com
}

pub fn apply_audio_device_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return Ok(());
    }
    if let Some(name) = c.strip_prefix("default_out:") {
        return crate::windows_audio_com::set_default_output(name);
    }
    if let Some(name) = c.strip_prefix("default_in:") {
        return crate::windows_audio_com::set_default_input(name);
    }
    if let Some(name) = c.strip_prefix("default:") {
        return crate::windows_audio_com::set_default_output(name);
    }
    Err(DomainError::ValidationFailed(format!(
        "未知音频命令 '{}'",
        c
    )))
}

// -------------------- Display monitors / HDR --------------------

pub fn display_topology_summary() -> String {
    use windows_sys::Win32::Devices::Display::{
        DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig,
        DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_DEVICE_INFO_HEADER,
        DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
        QDC_ONLY_ACTIVE_PATHS,
    };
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

        let mut hdr_parts = Vec::new();
        let mut path_count: u32 = 0;
        let mut mode_count: u32 = 0;
        let g = GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count);
        if g == 0 && path_count > 0 && mode_count > 0 {
            let mut paths = vec![std::mem::zeroed::<DISPLAYCONFIG_PATH_INFO>(); path_count as usize];
            let mut modes = vec![std::mem::zeroed::<DISPLAYCONFIG_MODE_INFO>(); mode_count as usize];
            // QDC_ONLY_ACTIVE_PATHS requires currenttopologyid == NULL
            let q = QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut path_count,
                paths.as_mut_ptr(),
                &mut mode_count,
                modes.as_mut_ptr(),
                ptr::null_mut(),
            );
            if q == 0 {
                for p in paths.iter().take(path_count as usize) {
                    let mut info: DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO = std::mem::zeroed();
                    info.header = DISPLAYCONFIG_DEVICE_INFO_HEADER {
                        r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
                        size: std::mem::size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32,
                        adapterId: p.targetInfo.adapterId,
                        id: p.targetInfo.id,
                    };
                    let hr = DisplayConfigGetDeviceInfo(&mut info.header);
                    if hr == 0 {
                        let value = info.Anonymous.value;
                        let supported = value & 0x1 != 0;
                        let enabled = value & 0x2 != 0;
                        hdr_parts.push(format!(
                            "target{} supported={} enabled={}",
                            p.targetInfo.id, supported, enabled
                        ));
                    } else {
                        hdr_parts.push(format!(
                            "target{} query_failed={}",
                            p.targetInfo.id, hr
                        ));
                    }
                }
            } else {
                hdr_parts.push(format!("QueryDisplayConfig_failed={}", q));
            }
        } else {
            hdr_parts.push(format!("buffer_sizes_failed={}", g));
        }

        let hdr_note = if hdr_parts.is_empty() {
            "hdr=unavailable".into()
        } else {
            format!("hdr={}", hdr_parts.join(","))
        };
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
