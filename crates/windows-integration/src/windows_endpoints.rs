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


fn default_printer_name() -> String {
    use windows_sys::Win32::Graphics::Printing::GetDefaultPrinterW;
    unsafe {
        let mut len = 0u32;
        GetDefaultPrinterW(ptr::null_mut(), &mut len);
        if len == 0 {
            return "(none)".into();
        }
        let mut buf = vec![0u16; len as usize];
        let ok = GetDefaultPrinterW(buf.as_mut_ptr(), &mut len);
        if ok == 0 {
            return "(unknown)".into();
        }
        let name = from_wide(&buf);
        if name.is_empty() {
            "(none)".into()
        } else {
            name
        }
    }
}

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
            return format!("printers: none ; default={}", default_printer_name());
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
        let default_name = default_printer_name();
        if names.is_empty() {
            format!("printers: none ; default={default_name}")
        } else {
            format!(
                "printers ({}): {} ; default={}",
                names.len(),
                names.join("||"),
                default_name
            )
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


fn wlan_connected_profile(
    handle: HANDLE,
    guid: &windows_sys::core::GUID,
    state: &str,
) -> String {
    use windows_sys::Win32::NetworkManagement::WiFi::{
        wlan_intf_opcode_current_connection, WlanFreeMemory, WlanQueryInterface,
        WLAN_CONNECTION_ATTRIBUTES,
    };
    if state != "connected" {
        return "(none)".into();
    }
    unsafe {
        let mut size = 0u32;
        let mut data: *mut core::ffi::c_void = ptr::null_mut();
        let mut opcode_type = 0i32;
        let e = WlanQueryInterface(
            handle,
            guid,
            wlan_intf_opcode_current_connection,
            ptr::null(),
            &mut size,
            &mut data,
            &mut opcode_type,
        );
        if e != 0 || data.is_null() {
            return "(unknown)".into();
        }
        let attrs = &*(data as *const WLAN_CONNECTION_ATTRIBUTES);
        let profile = from_wide(&attrs.strProfileName);
        WlanFreeMemory(data as *const _);
        if profile.is_empty() {
            "(unknown)".into()
        } else {
            profile
        }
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

            let connected = wlan_connected_profile(handle, &iface.InterfaceGuid, state);
            parts.push(format!(
                "iface={} state={} connected={} ssids={} profiles={}",
                desc,
                state,
                connected,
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


fn wifi_import_profile(path_or_xml: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::NetworkManagement::WiFi::{WlanCloseHandle, WlanSetProfile};
    let raw = path_or_xml.trim();
    if raw.is_empty() {
        return Err(DomainError::ValidationFailed(
            "import_profile: 需要 WLANProfile XML 文件路径或内联 XML".into(),
        ));
    }
    let xml = if raw.starts_with('<') || raw.starts_with("<?xml") {
        raw.to_string()
    } else {
        std::fs::read_to_string(raw).map_err(|e| {
            DomainError::ValidationFailed(format!("读取 Wi-Fi 配置文件失败: {e}"))
        })?
    };
    if !xml.to_ascii_lowercase().contains("wlanprofile") {
        return Err(DomainError::ValidationFailed(
            "内容不像 WLANProfile XML（企业 EAP 配置请导出系统配置或使用系统向导）".into(),
        ));
    }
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
        WlanCloseHandle(handle, ptr::null());
        if e != 0 {
            return Err(DomainError::ProviderError(format!(
                "WlanSetProfile(import) 失败 code={} reason={}（EAP/证书配置可能仍需系统向导）",
                e, reason
            )));
        }
    }
    Ok(())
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
    if let Some(rest) = c.strip_prefix("import_profile:") {
        // Enterprise / EAP: accept a full WLANProfile XML path or inline XML.
        // Does not steal secrets; caller must already have the profile XML.
        return wifi_import_profile(rest.trim());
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


// -------------------- Dial-up (RAS non-VPN) --------------------

pub fn dialup_summary() -> String {
    use windows_sys::Win32::NetworkManagement::Rras::{
        RasEnumEntriesW, RASENTRYNAMEW,
    };
    unsafe {
        let mut cb: u32 = 0;
        let mut count: u32 = 0;
        let _ = RasEnumEntriesW(ptr::null(), ptr::null(), ptr::null_mut(), &mut cb, &mut count);
        if cb == 0 {
            return "dialup: entries=(none) ; note=ras_enum_non_vpn".into();
        }
        let entry_size = std::mem::size_of::<RASENTRYNAMEW>() as u32;
        let n = (cb / entry_size).max(1);
        let mut entries = vec![std::mem::zeroed::<RASENTRYNAMEW>(); n as usize];
        for e in &mut entries {
            e.dwSize = entry_size;
        }
        let mut cb2 = entry_size * n;
        let mut count2 = 0u32;
        let err = RasEnumEntriesW(
            ptr::null(),
            ptr::null(),
            entries.as_mut_ptr(),
            &mut cb2,
            &mut count2,
        );
        if err != 0 && count2 == 0 {
            return format!("dialup: enum_failed code={err} ; note=ras_enum_non_vpn");
        }
        // Heuristic: keep entries whose name does not look like typical VPN labels.
        // Full device-type filter needs RasGetEntryPropertiesW; names still help users.
        let mut names = Vec::new();
        for i in 0..(count2 as usize).min(entries.len()) {
            let name = from_wide(&entries[i].szEntryName);
            if name.is_empty() {
                continue;
            }
            let l = name.to_ascii_lowercase();
            if l.contains("vpn") || l.contains("ikev2") || l.contains("l2tp") || l.contains("sstp") || l.contains("pptp") {
                continue;
            }
            names.push(name);
        }
        if names.is_empty() {
            "dialup: entries=(none) ; note=ras_enum_non_vpn".into()
        } else {
            format!(
                "dialup: count={} entries={} ; note=ras_enum_non_vpn",
                names.len(),
                names.join("||")
            )
        }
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

fn vpn_connect(entry: &str, username: Option<&str>, password: Option<&str>) -> Result<(), DomainError> {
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
            copy_to_fixed(&mut params.szEntryName, entry);
        }
        if let Some(user) = username {
            if !user.is_empty() {
                copy_to_fixed(&mut params.szUserName, user);
            }
        }
        if let Some(pass) = password {
            copy_to_fixed(&mut params.szPassword, pass);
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
        params.szPassword.fill(0);
        if e != 0 {
            return Err(DomainError::ProviderError(format!(
                "RasDialW 失败 code={}（条目 '{}'）。可在应用内填写用户名/密码后重试；交互式凭据对话框仍请用系统 VPN 页",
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
        let want = entry.map(|s| s.trim()).filter(|s| !s.is_empty());
        let mut hung = 0u32;
        for i in 0..ccount as usize {
            let name = from_wide(&conns[i].szEntryName);
            if want.map(|w| w == name).unwrap_or(true) {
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
            return Err(DomainError::ProviderError(format!(
                "未找到要断开的 VPN 连接 '{}'",
                want.unwrap_or("(any)")
            )));
        }
        Ok(())
    }
}

fn vpn_create_entry(name: &str, server: &str, kind: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::NetworkManagement::Rras::{
        RasSetEntryPropertiesW, ET_Optional, RASET_Vpn, RASFP_Ppp, RASNP_Ip, RASNP_Ipv6,
        RASEO_RemoteDefaultGateway, RASEO_RequireMsCHAP2, RASEO_ShowDialingProgress,
        VS_Ikev2Only, VS_L2tpOnly, VS_PptpOnly, VS_SstpOnly, RASENTRYW,
    };
    let name = name.trim();
    let server = server.trim();
    if name.is_empty() || server.is_empty() {
        return Err(DomainError::ValidationFailed(
            "新建 VPN 需要非空的名称与服务器地址".into(),
        ));
    }
    let strategy = match kind.trim().to_ascii_lowercase().as_str() {
        "pptp" => VS_PptpOnly,
        "l2tp" => VS_L2tpOnly,
        "sstp" => VS_SstpOnly,
        "ikev2" | "ike" => VS_Ikev2Only,
        "" => VS_SstpOnly,
        other => {
            return Err(DomainError::ValidationFailed(format!(
                "未知 VPN 类型 '{}'（支持 pptp/l2tp/sstp/ikev2）",
                other
            )));
        }
    };
    unsafe {
        let mut entry: RASENTRYW = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<RASENTRYW>() as u32;
        entry.dwType = RASET_Vpn;
        entry.dwfOptions =
            RASEO_RemoteDefaultGateway | RASEO_RequireMsCHAP2 | RASEO_ShowDialingProgress;
        entry.dwfNetProtocols = RASNP_Ip | RASNP_Ipv6;
        entry.dwFramingProtocol = RASFP_Ppp;
        entry.dwEncryptionType = ET_Optional;
        entry.dwVpnStrategy = strategy;
        copy_to_fixed(&mut entry.szLocalPhoneNumber, server);
        copy_to_fixed(&mut entry.szDeviceType, "vpn");
        let name_w = wide(name);
        let e = RasSetEntryPropertiesW(
            ptr::null(),
            name_w.as_ptr(),
            &entry,
            entry.dwSize,
            ptr::null(),
            0,
        );
        if e != 0 {
            return Err(DomainError::ProviderError(format!(
                "RasSetEntryPropertiesW 失败 code={}（名称 '{}'）。复杂认证/证书 VPN 请用系统向导",
                e, name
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
    if let Some(rest) = c.strip_prefix("connect_auth:") {
        let parts: Vec<&str> = rest.split('\u{1f}').collect();
        if parts.len() < 3 {
            return Err(DomainError::ValidationFailed(
                "connect_auth 格式为 connect_auth:名称<US>用户名<US>密码".into(),
            ));
        }
        return vpn_connect(parts[0], Some(parts[1]), Some(parts[2]));
    }
    if let Some(rest) = c.strip_prefix("create:") {
        let parts: Vec<&str> = rest.split('\u{1f}').collect();
        if parts.len() < 2 {
            return Err(DomainError::ValidationFailed(
                "create 格式为 create:名称<US>服务器<US>类型(pptp|l2tp|sstp|ikev2)".into(),
            ));
        }
        let kind = parts.get(2).copied().unwrap_or("sstp");
        return vpn_create_entry(parts[0], parts[1], kind);
    }
    if let Some(name) = c.strip_prefix("connect:") {
        return vpn_connect(name, None, None);
    }
    Err(DomainError::ValidationFailed(format!(
        "未知 VPN 命令 '{}'（支持 connect: / connect_auth: / create: / hangup: / disconnect）",
        c
    )))
}

// -------------------- Bluetooth --------------------

fn bluetooth_list_devices() -> Vec<String> {
    use windows_sys::Win32::Devices::Bluetooth::{
        BluetoothFindDeviceClose, BluetoothFindFirstDevice, BluetoothFindNextDevice,
        BLUETOOTH_DEVICE_INFO, BLUETOOTH_DEVICE_SEARCH_PARAMS,
    };
    let mut out = Vec::new();
    unsafe {
        let mut search: BLUETOOTH_DEVICE_SEARCH_PARAMS = std::mem::zeroed();
        search.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32;
        search.fReturnAuthenticated = 1;
        search.fReturnRemembered = 1;
        search.fReturnUnknown = 0;
        search.fReturnConnected = 1;
        search.fIssueInquiry = 0;
        search.cTimeoutMultiplier = 0;
        search.hRadio = ptr::null_mut();
        let mut info: BLUETOOTH_DEVICE_INFO = std::mem::zeroed();
        info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
        let find = BluetoothFindFirstDevice(&search, &mut info);
        if find.is_null() {
            return out;
        }
        loop {
            let name = from_wide(&info.szName);
            if !name.is_empty() {
                let tag = if info.fConnected != 0 {
                    format!("{}[connected*]", name)
                } else if info.fAuthenticated != 0 || info.fRemembered != 0 {
                    format!("{}[paired]", name)
                } else {
                    name
                };
                out.push(tag);
            }
            info = std::mem::zeroed();
            info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
            if BluetoothFindNextDevice(find, &mut info) == 0 {
                break;
            }
        }
        BluetoothFindDeviceClose(find);
    }
    out
}


use std::sync::Mutex;
use std::sync::OnceLock;

fn nearby_cache() -> &'static Mutex<Vec<(String, String, u64)>> {
    static CACHE: OnceLock<Mutex<Vec<(String, String, u64)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(Vec::new()))
}

fn format_bt_address(addr: &windows_sys::Win32::Devices::Bluetooth::BLUETOOTH_ADDRESS) -> String {
    // Prefer the 6-byte form; fall back to ullLong packing.
    unsafe {
        let bytes = addr.Anonymous.rgBytes;
        format!(
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5]
        )
    }
}

fn bt_addr_ull(addr: &windows_sys::Win32::Devices::Bluetooth::BLUETOOTH_ADDRESS) -> u64 {
    unsafe { addr.Anonymous.ullLong }
}

/// Active inquiry for nearby (unauthenticated) devices. Results are cached for summary + pair.
fn bluetooth_discover_nearby() -> Result<Vec<(String, String, u64)>, DomainError> {
    use windows_sys::Win32::Devices::Bluetooth::{
        BluetoothFindDeviceClose, BluetoothFindFirstDevice, BluetoothFindNextDevice,
        BLUETOOTH_DEVICE_INFO, BLUETOOTH_DEVICE_SEARCH_PARAMS,
    };
    let mut out: Vec<(String, String, u64)> = Vec::new();
    unsafe {
        let mut search: BLUETOOTH_DEVICE_SEARCH_PARAMS = std::mem::zeroed();
        search.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32;
        search.fReturnAuthenticated = 1;
        search.fReturnRemembered = 1;
        search.fReturnUnknown = 1;
        search.fReturnConnected = 1;
        search.fIssueInquiry = 1;
        // ~1.28s * multiplier; keep responsive but long enough for inquiry
        search.cTimeoutMultiplier = 4;
        search.hRadio = ptr::null_mut();
        let mut info: BLUETOOTH_DEVICE_INFO = std::mem::zeroed();
        info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
        let find = BluetoothFindFirstDevice(&search, &mut info);
        if find.is_null() {
            // Empty inquiry is not fatal — clear cache and report none.
            if let Ok(mut g) = nearby_cache().lock() {
                g.clear();
            }
            return Ok(out);
        }
        loop {
            let name = from_wide(&info.szName);
            let addr_s = format_bt_address(&info.Address);
            let ull = bt_addr_ull(&info.Address);
            let label = if name.is_empty() {
                format!("({addr_s})")
            } else {
                name
            };
            if !out.iter().any(|(_, a, _)| a == &addr_s) {
                out.push((label, addr_s, ull));
            }
            info = std::mem::zeroed();
            info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
            if BluetoothFindNextDevice(find, &mut info) == 0 {
                break;
            }
        }
        BluetoothFindDeviceClose(find);
    }
    if let Ok(mut g) = nearby_cache().lock() {
        *g = out.clone();
    }
    Ok(out)
}

fn bluetooth_pair_device(target: &str, pin: Option<&str>) -> Result<(), DomainError> {
    use windows_sys::Win32::Devices::Bluetooth::{
        BluetoothAuthenticateDevice, BluetoothFindDeviceClose, BluetoothFindFirstDevice,
        BluetoothFindNextDevice, BLUETOOTH_DEVICE_INFO, BLUETOOTH_DEVICE_SEARCH_PARAMS,
        BLUETOOTH_MAX_PASSKEY_SIZE,
    };
    let target = target.trim();
    if target.is_empty() {
        return Err(DomainError::ValidationFailed(
            "pair: 后需要设备名或地址（可先 discover）".into(),
        ));
    }
    let target_l = target.to_ascii_lowercase();
    // Prefer a cached nearby hit so we pair the inquired device, not only remembered ones.
    let cached = nearby_cache()
        .lock()
        .ok()
        .and_then(|g| {
            g.iter()
                .find(|(n, a, _)| {
                    n.to_ascii_lowercase() == target_l
                        || a.to_ascii_lowercase() == target_l
                        || n.to_ascii_lowercase().contains(&target_l)
                })
                .map(|(n, a, u)| (n.clone(), a.clone(), *u))
        });

    unsafe {
        let mut search: BLUETOOTH_DEVICE_SEARCH_PARAMS = std::mem::zeroed();
        search.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32;
        search.fReturnAuthenticated = 1;
        search.fReturnRemembered = 1;
        search.fReturnUnknown = 1;
        search.fReturnConnected = 1;
        // If we have a cache hit, skip another long inquiry; otherwise inquire once.
        search.fIssueInquiry = if cached.is_some() { 0 } else { 1 };
        search.cTimeoutMultiplier = if cached.is_some() { 0 } else { 3 };
        search.hRadio = ptr::null_mut();
        let mut info: BLUETOOTH_DEVICE_INFO = std::mem::zeroed();
        info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
        let find = BluetoothFindFirstDevice(&search, &mut info);
        if find.is_null() && cached.is_none() {
            return Err(DomainError::ProviderError(
                "未找到蓝牙设备（可先点「扫描附近设备」）".into(),
            ));
        }
        let mut matched: Option<BLUETOOTH_DEVICE_INFO> = None;
        if !find.is_null() {
            loop {
                let name = from_wide(&info.szName);
                let addr_s = format_bt_address(&info.Address);
                let name_l = name.to_ascii_lowercase();
                let addr_l = addr_s.to_ascii_lowercase();
                let hit = name_l == target_l
                    || addr_l == target_l
                    || (!name_l.is_empty() && name_l.contains(&target_l))
                    || cached
                        .as_ref()
                        .map(|(_, a, u)| a == &addr_s || bt_addr_ull(&info.Address) == *u)
                        .unwrap_or(false);
                if hit {
                    matched = Some(info);
                    break;
                }
                info = std::mem::zeroed();
                info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
                if BluetoothFindNextDevice(find, &mut info) == 0 {
                    break;
                }
            }
            BluetoothFindDeviceClose(find);
        }

        let mut device = matched.ok_or_else(|| {
            DomainError::ProviderError(format!(
                "未找到名为/地址为「{target}」的附近或已记录蓝牙设备；请先扫描"
            ))
        })?;

        // Transparent pairing when PIN is provided; otherwise API may show the Bluetooth wizard
        // (still not ms-settings:bluetooth).
        let err = match pin.map(str::trim).filter(|p| !p.is_empty()) {
            Some(pass) => {
                if pass.chars().count() > BLUETOOTH_MAX_PASSKEY_SIZE as usize {
                    return Err(DomainError::ValidationFailed(format!(
                        "PIN 过长（最多 {} 字符）",
                        BLUETOOTH_MAX_PASSKEY_SIZE
                    )));
                }
                let mut pass_w = wide(pass);
                BluetoothAuthenticateDevice(
                    ptr::null_mut(),
                    ptr::null_mut(),
                    &mut device,
                    pass_w.as_mut_ptr(),
                    (pass_w.len() - 1) as u32,
                )
            }
            None => BluetoothAuthenticateDevice(
                ptr::null_mut(),
                ptr::null_mut(),
                &mut device,
                ptr::null(),
                0,
            ),
        };
        if err != 0 {
            return Err(DomainError::ProviderError(format!(
                "BluetoothAuthenticateDevice 失败 code={err}（经典 PIN 配对；部分 BLE/SSP 设备仍需系统页）"
            )));
        }
        Ok(())
    }
}

fn bluetooth_pnp_adapters() -> Vec<(u32, String, bool)> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_DevNode_Status, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo,
        SetupDiGetClassDevsW, SetupDiGetDeviceRegistryPropertyW, CM_PROB_DISABLED, CR_SUCCESS,
        DIGCF_PRESENT, GUID_DEVCLASS_BLUETOOTH, SPDRP_DEVICEDESC, SPDRP_FRIENDLYNAME,
        SP_DEVINFO_DATA,
    };
    let mut adapters = Vec::new();
    unsafe {
        let set = SetupDiGetClassDevsW(
            &GUID_DEVCLASS_BLUETOOTH,
            ptr::null(),
            ptr::null_mut(),
            DIGCF_PRESENT,
        );
        // HDEVINFO is isize in windows-sys 0.59; invalid is -1
        if set == -1 || set == 0 {
            return adapters;
        }
        let mut index = 0u32;
        loop {
            let mut data: SP_DEVINFO_DATA = std::mem::zeroed();
            data.cbSize = std::mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set, index, &mut data) == 0 {
                break;
            }
            index += 1;
            let mut name_buf = vec![0u16; 512];
            let mut reg_type = 0u32;
            let mut required = 0u32;
            let mut ok = SetupDiGetDeviceRegistryPropertyW(
                set,
                &data,
                SPDRP_FRIENDLYNAME,
                &mut reg_type,
                name_buf.as_mut_ptr() as *mut u8,
                (name_buf.len() * 2) as u32,
                &mut required,
            );
            if ok == 0 {
                ok = SetupDiGetDeviceRegistryPropertyW(
                    set,
                    &data,
                    SPDRP_DEVICEDESC,
                    &mut reg_type,
                    name_buf.as_mut_ptr() as *mut u8,
                    (name_buf.len() * 2) as u32,
                    &mut required,
                );
            }
            let name = if ok != 0 {
                from_wide(&name_buf)
            } else {
                format!("bt-{}", data.DevInst)
            };
            let mut status = 0u32;
            let mut problem = 0u32;
            let cr = CM_Get_DevNode_Status(&mut status, &mut problem, data.DevInst, 0);
            let is_disabled = cr == CR_SUCCESS && problem == CM_PROB_DISABLED;
            adapters.push((data.DevInst, name, !is_disabled));
        }
        SetupDiDestroyDeviceInfoList(set);
    }
    adapters
}

fn apply_bluetooth_discovery_toggle(enable: bool) -> Result<(), DomainError> {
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
                "蓝牙可发现/可连接切换 API 返回失败 (incoming={}, discovery={})",
                ok_in, ok_disc
            )));
        }
        if enable && (!connectable || !discoverable) {
            return Err(DomainError::ProviderError(format!(
                "蓝牙 API 调用成功但状态未变为可连接/可发现 (connectable={connectable}, discoverable={discoverable})"
            )));
        }
        if !enable && (connectable || discoverable) {
            return Err(DomainError::ProviderError(format!(
                "蓝牙 API 调用成功但状态仍为可连接/可发现 (connectable={connectable}, discoverable={discoverable})"
            )));
        }
        Ok(())
    }
}

fn bluetooth_set_pnp_power(enable: bool) -> Result<(), DomainError> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Disable_DevNode, CM_Enable_DevNode, CM_DISABLE_PERSIST, CR_SUCCESS,
    };
    let adapters = bluetooth_pnp_adapters();
    if adapters.is_empty() {
        return apply_bluetooth_discovery_toggle(enable);
    }
    let mut changed = 0u32;
    let mut last_err = 0u32;
    for (devinst, _name, currently_enabled) in &adapters {
        if enable == *currently_enabled {
            continue;
        }
        let cr = unsafe {
            if enable {
                CM_Enable_DevNode(*devinst, 0)
            } else {
                CM_Disable_DevNode(*devinst, CM_DISABLE_PERSIST)
            }
        };
        if cr != CR_SUCCESS {
            last_err = cr;
        } else {
            changed += 1;
        }
    }
    if changed == 0 && last_err != 0 {
        return Err(DomainError::ProviderError(format!(
            "蓝牙 PnP 电源切换失败 CONFIGRET={}（可能需要管理员权限）。配对仍请用系统蓝牙页",
            last_err
        )));
    }
    if changed == 0 {
        return Ok(());
    }
    let after = bluetooth_pnp_adapters();
    let any_on = after.iter().any(|(_, _, on)| *on);
    if enable && !any_on {
        return Err(DomainError::ProviderError(
            "已请求启用蓝牙适配器，但设备节点仍显示禁用。请确认权限或使用系统蓝牙页".into(),
        ));
    }
    if !enable && any_on {
        return Err(DomainError::ProviderError(
            "已请求禁用蓝牙适配器，但仍有设备节点处于启用。请确认权限或使用系统蓝牙页".into(),
        ));
    }
    Ok(())
}

pub fn bluetooth_summary() -> String {
    use windows_sys::Win32::Devices::Bluetooth::{
        BluetoothFindFirstRadio, BluetoothFindRadioClose, BluetoothGetRadioInfo,
        BluetoothIsConnectable, BluetoothIsDiscoverable, BLUETOOTH_FIND_RADIO_PARAMS,
        BLUETOOTH_RADIO_INFO,
    };
    let adapters = bluetooth_pnp_adapters();
    let any_enabled = adapters.iter().any(|(_, _, on)| *on);
    let devices = bluetooth_list_devices();
    let devices_field = if devices.is_empty() {
        "(none)".to_string()
    } else {
        devices.join("||")
    };
    let nearby_field = {
        let g = nearby_cache().lock().ok();
        match g {
            Some(list) if !list.is_empty() => list
                .iter()
                .map(|(n, a, _)| format!("{n}@{a}"))
                .collect::<Vec<_>>()
                .join("||"),
            _ => "(none)".to_string(),
        }
    };

    unsafe {
        let params = BLUETOOTH_FIND_RADIO_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
        };
        let mut radio: HANDLE = ptr::null_mut();
        let find = BluetoothFindFirstRadio(&params, &mut radio);
        if !find.is_null() && !radio.is_null() {
            let mut info: BLUETOOTH_RADIO_INFO = std::mem::zeroed();
            info.dwSize = std::mem::size_of::<BLUETOOTH_RADIO_INFO>() as u32;
            let g = BluetoothGetRadioInfo(radio, &mut info);
            let name = if g == 0 {
                from_wide(&info.szName)
            } else {
                adapters
                    .first()
                    .map(|(_, n, _)| n.clone())
                    .unwrap_or_else(|| "radio".into())
            };
            let connectable = BluetoothIsConnectable(radio) != 0;
            let discoverable = BluetoothIsDiscoverable(radio) != 0;
            BluetoothFindRadioClose(find);
            return format!(
                "bluetooth: power=on radio={} connectable={} discoverable={} devices={} nearby={} ; note=in_app_discover_pair",
                name, connectable, discoverable, devices_field, nearby_field
            );
        }
    }

    if !adapters.is_empty() && !any_enabled {
        let name = adapters
            .first()
            .map(|(_, n, _)| n.clone())
            .unwrap_or_else(|| "adapter".into());
        return format!(
            "bluetooth: power=off radio={} connectable=false discoverable=false devices={} nearby={} ; note=in_app_discover_pair",
            name, devices_field, nearby_field
        );
    }
    if adapters.is_empty() {
        return "bluetooth: power=unknown radio=(none) connectable=false discoverable=false devices=(none) nearby=(none) ; note=no_adapter".into();
    }
    format!(
        "bluetooth: power=unknown radio={} connectable=false discoverable=false devices={} nearby={} ; note=in_app_discover_pair",
        adapters.first().map(|(_, n, _)| n.as_str()).unwrap_or("adapter"),
        devices_field,
        nearby_field
    )
}

#[allow(dead_code)]
pub fn bluetooth_radio_powered() -> bool {
    bluetooth_summary().contains("power=on")
}


fn bluetooth_remove_device(name_or_addr: &str) -> Result<(), DomainError> {
    use windows_sys::Win32::Devices::Bluetooth::{
        BluetoothFindDeviceClose, BluetoothFindFirstDevice, BluetoothFindNextDevice,
        BluetoothRemoveDevice, BLUETOOTH_DEVICE_INFO, BLUETOOTH_DEVICE_SEARCH_PARAMS,
    };
    let target = name_or_addr.trim();
    if target.is_empty() {
        return Err(DomainError::ValidationFailed("remove: 后需要设备名".into()));
    }
    let target_l = target.to_ascii_lowercase();
    unsafe {
        let mut search: BLUETOOTH_DEVICE_SEARCH_PARAMS = std::mem::zeroed();
        search.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32;
        search.fReturnAuthenticated = 1;
        search.fReturnRemembered = 1;
        search.fReturnUnknown = 0;
        search.fReturnConnected = 1;
        search.fIssueInquiry = 0;
        search.hRadio = ptr::null_mut();
        let mut info: BLUETOOTH_DEVICE_INFO = std::mem::zeroed();
        info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
        let find = BluetoothFindFirstDevice(&search, &mut info);
        if find.is_null() {
            return Err(DomainError::ProviderError("未找到可管理的蓝牙设备列表".into()));
        }
        let mut matched_name = None;
        let mut matched_addr = None;
        loop {
            let name = from_wide(&info.szName);
            let name_l = name.to_ascii_lowercase();
            if !name.is_empty() && (name_l == target_l || name_l.contains(&target_l)) {
                matched_name = Some(name);
                matched_addr = Some(info.Address);
                break;
            }
            info = std::mem::zeroed();
            info.dwSize = std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
            if BluetoothFindNextDevice(find, &mut info) == 0 {
                break;
            }
        }
        BluetoothFindDeviceClose(find);
        let (Some(name), Some(addr)) = (matched_name, matched_addr) else {
            return Err(DomainError::ProviderError(format!(
                "未找到名为「{target}」的已配对蓝牙设备"
            )));
        };
        let err = BluetoothRemoveDevice(&addr);
        if err != 0 {
            return Err(DomainError::ProviderError(format!(
                "BluetoothRemoveDevice({name}) 失败 code={err}"
            )));
        }
        Ok(())
    }
}

pub fn apply_bluetooth_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return Ok(());
    }
    if c.eq_ignore_ascii_case("power:on") || c.eq_ignore_ascii_case("on") {
        return bluetooth_set_pnp_power(true);
    }
    if c.eq_ignore_ascii_case("power:off") || c.eq_ignore_ascii_case("off") {
        return bluetooth_set_pnp_power(false);
    }
    if let Some(rest) = c.strip_prefix("discovery:") {
        let on = rest.eq_ignore_ascii_case("on") || rest == "1" || rest.eq_ignore_ascii_case("true");
        let off = rest.eq_ignore_ascii_case("off") || rest == "0" || rest.eq_ignore_ascii_case("false");
        if on {
            return apply_bluetooth_discovery_toggle(true);
        }
        if off {
            return apply_bluetooth_discovery_toggle(false);
        }
    }
    if let Some(name) = c.strip_prefix("remove:") {
        return bluetooth_remove_device(name);
    }
    if c.eq_ignore_ascii_case("discover")
        || c.eq_ignore_ascii_case("scan_nearby")
        || c.eq_ignore_ascii_case("inquiry")
    {
        let _found = bluetooth_discover_nearby()?;
        return Ok(());
    }
    if let Some(rest) = c.strip_prefix("pair:") {
        let rest = rest.trim();
        if rest.eq_ignore_ascii_case("open") {
            // Fallback only: opens the system Bluetooth page. Prefer discover + pair:<name>.
            let _ = crate::hidden_command("cmd")
                .args(["/C", "start", "", "ms-settings:bluetooth"])
                .status();
            return Ok(());
        }
        let sep = char::from_u32(0x1f).unwrap();
        let (name, pin) = if let Some((n, p)) = rest.split_once(sep) {
            (n, Some(p))
        } else {
            (rest, None)
        };
        return bluetooth_pair_device(name, pin);
    }
    if c.eq_ignore_ascii_case("pair") {
        return Err(DomainError::ValidationFailed(
            "请使用 pair:<设备名或地址>，可选附带 PIN（用单元分隔符连接）；先 discover 扫描附近设备".into(),
        ));
    }
    Err(DomainError::ValidationFailed(format!(
        "未知蓝牙命令 '{}'（支持 power:on/off、discovery:on|off、discover、pair:<名>[+PIN]、remove:<名>、pair:open、refresh）",
        c
    )))
}

/// Backward-compatible toggle used by older Bool control paths.
pub fn apply_bluetooth_toggle(enable: bool) -> Result<(), DomainError> {
    bluetooth_set_pnp_power(enable)
}

pub fn default_apps_summary() -> String {
    use windows_sys::Win32::UI::Shell::{
        AssocQueryStringW, ASSOCF_NONE, ASSOCSTR_FRIENDLYAPPNAME,
    };
    const ASSOCS: &[(&str, &str)] = &[
        ("http", "浏览器(http)"),
        ("https", "浏览器(https)"),
        (".html", "HTML"),
        (".pdf", "PDF"),
        (".mp4", "视频(mp4)"),
        (".mp3", "音频(mp3)"),
        ("mailto", "邮件"),
    ];
    let mut parts = Vec::new();
    for (assoc, label) in ASSOCS {
        let wassoc = wide(assoc);
        let mut needed: u32 = 0;
        unsafe {
            let hr = AssocQueryStringW(
                ASSOCF_NONE,
                ASSOCSTR_FRIENDLYAPPNAME,
                wassoc.as_ptr(),
                ptr::null(),
                ptr::null_mut(),
                &mut needed,
            );
            // S_FALSE (1) often means buffer too small — still gives size
            let _ = hr;
            if needed == 0 {
                parts.push(format!("{}=未知", label));
                continue;
            }
            let mut buf = vec![0u16; needed as usize];
            let hr2 = AssocQueryStringW(
                ASSOCF_NONE,
                ASSOCSTR_FRIENDLYAPPNAME,
                wassoc.as_ptr(),
                ptr::null(),
                buf.as_mut_ptr(),
                &mut needed,
            );
            if hr2 < 0 {
                parts.push(format!("{}=未知", label));
            } else {
                parts.push(format!("{}={}", label, from_wide(&buf)));
            }
        }
    }
    format!(
        "defaults: {} ; note=UserChoice_protected_change_via_system",
        parts.join("||")
    )
}

pub fn apply_default_apps_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return Ok(());
    }
    Err(DomainError::ValidationFailed(
        "默认应用关联受 UserChoice 保护，应用内仅支持只读刷新；更改请打开系统默认应用页".into(),
    ))
}

// -------------------- Audio devices --------------------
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
    if let Some(name) = c.strip_prefix("comms_out:") {
        return crate::windows_audio_com::set_default_communications_output(name);
    }
    if let Some(name) = c.strip_prefix("comms_in:") {
        return crate::windows_audio_com::set_default_communications_input(name);
    }
    if let Some(rest) = c.strip_prefix("exclusive_allow:") {
        let on = matches!(rest.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true");
        return crate::windows_audio_com::set_exclusive_allow(on);
    }
    if let Some(rest) = c.strip_prefix("exclusive_priority:") {
        let on = matches!(rest.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true");
        return crate::windows_audio_com::set_exclusive_priority(on);
    }
    if let Some(rest) = c.strip_prefix("disable_sysex:") {
        let on = matches!(rest.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true");
        return crate::windows_audio_com::set_disable_enhancements(on);
    }
    if let Some(label) = c.strip_prefix("spatial:") {
        return crate::windows_audio_com::set_spatial_sound(label);
    }
    Err(DomainError::ValidationFailed(format!(
        "未知音频命令 '{}'（支持 default_out/in、comms_out/in、exclusive_allow/priority、disable_sysex、spatial）",
        c
    )))
}

// -------------------- Display monitors / HDR --------------------

fn enumerate_display_monitors() -> Vec<crate::DisplayMonitor> {
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW,
        DISPLAY_DEVICE_ACTIVE, DISPLAY_DEVICE_PRIMARY_DEVICE, ENUM_CURRENT_SETTINGS,
    };
    let mut monitors = Vec::new();
    unsafe {
        let mut i: u32 = 0;
        loop {
            let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
            dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
            if EnumDisplayDevicesW(ptr::null(), i, &mut dd, 0) == 0 {
                break;
            }
            if dd.StateFlags & DISPLAY_DEVICE_ACTIVE != 0 {
                let name = from_wide(&dd.DeviceString);
                let dev = from_wide(&dd.DeviceName);
                let primary = dd.StateFlags & DISPLAY_DEVICE_PRIMARY_DEVICE != 0;
                let mut dm: DEVMODEW = std::mem::zeroed();
                dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
                let (width, height, hz, x, y, orientation) = if EnumDisplaySettingsW(
                    dd.DeviceName.as_ptr(),
                    ENUM_CURRENT_SETTINGS,
                    &mut dm,
                ) != 0
                {
                    let pos = dm.Anonymous1.Anonymous2.dmPosition;
                    let ori = crate::display_topology_format::orientation_from_dmdo(
                        dm.Anonymous1.Anonymous2.dmDisplayOrientation,
                    );
                    (
                        dm.dmPelsWidth,
                        dm.dmPelsHeight,
                        dm.dmDisplayFrequency,
                        pos.x,
                        pos.y,
                        ori,
                    )
                } else {
                    (0, 0, 0, 0, 0, 0)
                };
                monitors.push(crate::DisplayMonitor {
                    label: name,
                    device: dev,
                    width,
                    height,
                    hz,
                    x,
                    y,
                    orientation,
                    primary,
                });
            }
            i += 1;
            if i > 16 {
                break;
            }
        }
    }
    monitors
}

fn display_hdr_suffix() -> String {
    use windows_sys::Win32::Devices::Display::{
        DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig,
        DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_DEVICE_INFO_HEADER,
        DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
        QDC_ONLY_ACTIVE_PATHS,
    };
    let mut hdr_parts = Vec::new();
    unsafe {
        let mut path_count: u32 = 0;
        let mut mode_count: u32 = 0;
        let g = GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count);
        if g == 0 && path_count > 0 && mode_count > 0 {
            let mut paths = vec![std::mem::zeroed::<DISPLAYCONFIG_PATH_INFO>(); path_count as usize];
            let mut modes = vec![std::mem::zeroed::<DISPLAYCONFIG_MODE_INFO>(); mode_count as usize];
            let q = QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut path_count,
                paths.as_mut_ptr(),
                &mut mode_count,
                modes.as_mut_ptr(),
                ptr::null_mut(),
            );
            if q == 0 {
                for (ti, p) in paths.iter().take(path_count as usize).enumerate() {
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
                            ti + 1,
                            supported,
                            enabled
                        ));
                    }
                }
            }
        }
    }
    if hdr_parts.is_empty() {
        "hdr=unavailable".into()
    } else {
        format!("hdr={}", hdr_parts.join(","))
    }
}

pub fn display_topology_summary() -> String {
    let monitors = enumerate_display_monitors();
    crate::format_display_topology_summary(&monitors, &display_hdr_suffix())
}

pub fn apply_display_topology_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty()
        || c.eq_ignore_ascii_case("refresh")
        || c.eq_ignore_ascii_case("idle")
        || c.eq_ignore_ascii_case("list")
    {
        return Ok(());
    }
    let mut monitors = enumerate_display_monitors();
    if monitors.is_empty() {
        return Err(DomainError::ProviderError("未枚举到活动显示器".into()));
    }
    crate::apply_topology_command_in_memory(&mut monitors, c)
        .map_err(DomainError::ValidationFailed)?;
    apply_monitor_layout(&monitors)?;
    let after = enumerate_display_monitors();
    verify_layout_readback(&monitors, &after, c)?;
    Ok(())
}

fn verify_layout_readback(
    expected: &[crate::DisplayMonitor],
    actual: &[crate::DisplayMonitor],
    cmd: &str,
) -> Result<(), DomainError> {
    for exp in expected {
        let Some(got) = crate::display_topology_format::find_monitor(actual, &exp.device) else {
            return Err(DomainError::ProviderError(format!(
                "显示布局回读缺少设备 {}",
                exp.device
            )));
        };
        if exp.primary != got.primary {
            return Err(DomainError::ProviderError(format!(
                "主显示器回读不符（cmd={}）：期望 primary={} 实际 got_primary={} device={}",
                cmd, exp.primary, got.primary, exp.device
            )));
        }
        if exp.x != got.x || exp.y != got.y {
            return Err(DomainError::ProviderError(format!(
                "位置回读不符 {}：期望 {},{} 实际 {},{}（cmd={}）",
                exp.device, exp.x, exp.y, got.x, got.y, cmd
            )));
        }
        if exp.orientation != got.orientation {
            return Err(DomainError::ProviderError(format!(
                "方向回读不符 {}：期望 {} 实际 {}（cmd={}）",
                exp.device, exp.orientation, got.orientation, cmd
            )));
        }
    }
    Ok(())
}

fn apply_monitor_layout(monitors: &[crate::DisplayMonitor]) -> Result<(), DomainError> {
    use windows_sys::Win32::Foundation::POINTL;
    use windows_sys::Win32::Graphics::Gdi::{
        ChangeDisplaySettingsExW, EnumDisplayDevicesW, EnumDisplaySettingsW, CDS_NORESET,
        CDS_SET_PRIMARY, CDS_UPDATEREGISTRY, DEVMODEW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ACTIVE,
        DISP_CHANGE_SUCCESSFUL, DM_DISPLAYORIENTATION, DM_POSITION, ENUM_CURRENT_SETTINGS,
    };
    unsafe {
        for m in monitors {
            let mut i: u32 = 0;
            let mut matched: Option<[u16; 32]> = None;
            loop {
                let mut dd: DISPLAY_DEVICEW = std::mem::zeroed();
                dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
                if EnumDisplayDevicesW(ptr::null(), i, &mut dd, 0) == 0 {
                    break;
                }
                if dd.StateFlags & DISPLAY_DEVICE_ACTIVE != 0 {
                    let dev = from_wide(&dd.DeviceName);
                    if dev.eq_ignore_ascii_case(&m.device) {
                        matched = Some(dd.DeviceName);
                        break;
                    }
                }
                i += 1;
                if i > 16 {
                    break;
                }
            }
            let Some(dev_wide) = matched else {
                return Err(DomainError::ValidationFailed(format!(
                    "应用布局时未找到显示器 {}",
                    m.device
                )));
            };
            let mut dm: DEVMODEW = std::mem::zeroed();
            dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
            if EnumDisplaySettingsW(dev_wide.as_ptr(), ENUM_CURRENT_SETTINGS, &mut dm) == 0 {
                return Err(DomainError::ProviderError(format!(
                    "EnumDisplaySettingsW 失败 {}",
                    m.device
                )));
            }
            let dmdo = crate::display_topology_format::dmdo_from_orientation(m.orientation)
                .ok_or_else(|| DomainError::ValidationFailed("无效方向".into()))?;
            dm.Anonymous1.Anonymous2.dmPosition = POINTL { x: m.x, y: m.y };
            dm.Anonymous1.Anonymous2.dmDisplayOrientation = dmdo;
            dm.dmFields |= DM_POSITION | DM_DISPLAYORIENTATION;
            let mut flags = CDS_UPDATEREGISTRY | CDS_NORESET;
            if m.primary {
                flags |= CDS_SET_PRIMARY;
            }
            let res = ChangeDisplaySettingsExW(
                dev_wide.as_ptr(),
                &dm,
                ptr::null_mut(),
                flags,
                ptr::null(),
            );
            if res != DISP_CHANGE_SUCCESSFUL as i32 {
                return Err(DomainError::ProviderError(format!(
                    "ChangeDisplaySettingsExW(NORESET) 失败 device={} code={}",
                    m.device, res
                )));
            }
        }
        let res = ChangeDisplaySettingsExW(
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            0,
            ptr::null(),
        );
        if res != DISP_CHANGE_SUCCESSFUL as i32 {
            return Err(DomainError::ProviderError(format!(
                "ChangeDisplaySettingsExW(commit) 失败 code={}",
                res
            )));
        }
    }
    Ok(())
}

pub fn volume_mixer_summary() -> String {
    crate::windows_audio_com::volume_mixer_summary()
}

pub fn apply_volume_mixer_command(cmd: &str) -> Result<(), DomainError> {
    crate::windows_audio_com::apply_volume_mixer_command(cmd)
}

// -------------------- Ethernet (netsh IPv4) --------------------

fn run_netsh(args: &[&str]) -> Result<String, DomainError> {
    let output = crate::hidden_command("netsh")
        .args(args)
        .output()
        .map_err(|e| DomainError::ProviderError(format!("启动 netsh 失败: {e}")))?;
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
            "netsh {} 失败: {detail}",
            args.join(" ")
        )));
    }
    Ok(stdout)
}

fn ethernet_iface_names() -> Vec<String> {
    let Ok(out) = run_netsh(&["interface", "ipv4", "show", "interfaces"]) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for line in out.lines() {
        let t = line.trim();
        if t.is_empty() || t.contains("Idx") || t.contains("---") {
            continue;
        }
        let parts: Vec<&str> = t.split_whitespace().collect();
        if parts.len() >= 5 {
            let name = parts[4..].join(" ");
            if !name.is_empty() {
                names.push(name);
            }
        }
    }
    names
}

/// Rich ethernet summary: interface list + IPv4 config snippets via netsh.
pub fn ethernet_summary() -> String {
    let names = ethernet_iface_names();
    if names.is_empty() {
        use sysinfo::Networks;
        let nets = Networks::new_with_refreshed_list();
        let mut parts = Vec::new();
        for (name, data) in nets.iter().take(8) {
            parts.push(format!(
                "{} rx={:.1}MB tx={:.1}MB",
                name,
                data.total_received() as f64 / 1_048_576.0,
                data.total_transmitted() as f64 / 1_048_576.0
            ));
        }
        if parts.is_empty() {
            return "ethernet: adapters=(none) ; note=netsh_or_sysinfo".into();
        }
        return format!(
            "ethernet: adapters={} ; note=sysinfo_fallback",
            parts.join(" || ")
        );
    }

    let mut parts = Vec::new();
    for name in names.iter().take(8) {
        let cfg = run_netsh(&["interface", "ipv4", "show", "config", name]).unwrap_or_default();
        let mut mode = "unknown";
        let mut ip = String::new();
        let mut dns = String::new();
        for line in cfg.lines() {
            let l = line.to_ascii_lowercase();
            if l.contains("dhcp")
                && (l.contains("yes") || l.contains("是") || l.contains("enabled"))
            {
                mode = "dhcp";
            }
            if l.contains("dhcp")
                && (l.contains("no") || l.contains("否") || l.contains("disabled"))
            {
                mode = "static";
            }
            if l.contains("ip address") || l.contains("ip 地址") || l.contains("ip地址") {
                if let Some(rest) = line.split(':').nth(1) {
                    ip = rest.trim().to_string();
                }
            }
            if l.contains("dns server") || l.contains("dns 服务器") || l.contains("dns服务器") {
                if let Some(rest) = line.split(':').nth(1) {
                    let v = rest.trim();
                    if !v.is_empty() && dns.is_empty() {
                        dns = v.to_string();
                    }
                }
            }
        }
        parts.push(format!(
            "{}|mode={}|ip={}|dns={}",
            name,
            mode,
            if ip.is_empty() { "-" } else { &ip },
            if dns.is_empty() { "-" } else { &dns }
        ));
    }
    format!(
        "ethernet: count={} ifaces={} ; note=netsh_ipv4_config",
        parts.len(),
        parts.join(" || ")
    )
}

fn validate_ipv4(s: &str) -> Result<(), DomainError> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return Err(DomainError::ValidationFailed(format!("无效 IPv4: {s}")));
    }
    for p in parts {
        let n: u32 = p
            .parse()
            .map_err(|_| DomainError::ValidationFailed(format!("无效 IPv4: {s}")))?;
        if n > 255 {
            return Err(DomainError::ValidationFailed(format!("无效 IPv4: {s}")));
        }
    }
    Ok(())
}

/// Commands: refresh|idle|list | dhcp:<adapter> | static:<adapter>|<ip>|<mask>[|<gateway>[|<dns>]]
pub fn apply_ethernet_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty()
        || c.eq_ignore_ascii_case("refresh")
        || c.eq_ignore_ascii_case("idle")
        || c.eq_ignore_ascii_case("list")
    {
        return Ok(());
    }
    if let Some(name) = c.strip_prefix("dhcp:") {
        let name = name.trim();
        if name.is_empty() {
            return Err(DomainError::ValidationFailed("dhcp: 后需要适配器名称".into()));
        }
        let _ = run_netsh(&[
            "interface",
            "ipv4",
            "set",
            "address",
            &format!("name={name}"),
            "source=dhcp",
        ])?;
        let _ = run_netsh(&[
            "interface",
            "ipv4",
            "set",
            "dnsservers",
            &format!("name={name}"),
            "source=dhcp",
        ]);
        return Ok(());
    }
    if let Some(rest) = c.strip_prefix("static:") {
        let parts: Vec<&str> = rest.split('|').map(str::trim).collect();
        if parts.len() < 3 {
            return Err(DomainError::ValidationFailed(
                "static 格式: static:<适配器>|<IP>|<掩码>[|<网关>[|<DNS>]]".into(),
            ));
        }
        let name = parts[0];
        let ip = parts[1];
        let mask = parts[2];
        let gateway = parts.get(3).copied().unwrap_or("");
        let dns = parts.get(4).copied().unwrap_or("");
        if name.is_empty() {
            return Err(DomainError::ValidationFailed("适配器名称不能为空".into()));
        }
        validate_ipv4(ip)?;
        validate_ipv4(mask)?;
        if !gateway.is_empty() {
            validate_ipv4(gateway)?;
        }
        if !dns.is_empty() {
            validate_ipv4(dns)?;
        }
        let mut args = vec![
            "interface".to_string(),
            "ipv4".to_string(),
            "set".to_string(),
            "address".to_string(),
            format!("name={name}"),
            "source=static".to_string(),
            format!("addr={ip}"),
            format!("mask={mask}"),
        ];
        if !gateway.is_empty() {
            args.push(format!("gateway={gateway}"));
        }
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let _ = run_netsh(&arg_refs)?;
        if !dns.is_empty() {
            let _ = run_netsh(&[
                "interface",
                "ipv4",
                "set",
                "dnsservers",
                &format!("name={name}"),
                "source=static",
                &format!("address={dns}"),
                "register=primary",
                "validate=no",
            ])?;
        }
        return Ok(());
    }
    Err(DomainError::ValidationFailed(format!(
        "未知以太网命令 '{c}'（支持 refresh|dhcp:<适配器>|static:<适配器>|<IP>|<掩码>[|<网关>[|<DNS>]]）"
    )))
}

/// Apply DNS profile to known IPv4/IPv6 interfaces via netsh.
pub fn apply_dns_profile(profile: &str) -> Result<(), DomainError> {
    use crate::dns_profile::{parse_dns_profile, DnsProfileSpec};

    let spec = parse_dns_profile(profile)?;
    let names = ethernet_iface_names();
    if names.is_empty() {
        return Err(DomainError::ProviderError(
            "未找到可用的网络接口，无法设置 DNS".into(),
        ));
    }

    let mut errors = Vec::new();
    match spec {
        DnsProfileSpec::Dhcp => {
            for name in &names {
                let e4 = run_netsh(&[
                    "interface",
                    "ipv4",
                    "set",
                    "dnsservers",
                    &format!("name={name}"),
                    "source=dhcp",
                ]);
                let e6 = run_netsh(&[
                    "interface",
                    "ipv6",
                    "set",
                    "dnsservers",
                    &format!("name={name}"),
                    "source=dhcp",
                ]);
                if e4.is_err() && e6.is_err() {
                    errors.push(format!("{name}: ipv4={} ipv6={}", e4.unwrap_err(), e6.unwrap_err()));
                }
            }
        }
        DnsProfileSpec::Preset {
            primary_v4,
            secondary_v4,
            primary_v6,
            secondary_v6,
        } => {
            for name in &names {
                if let Err(e) = set_static_dns(name, "ipv4", primary_v4, secondary_v4) {
                    errors.push(format!("{name}/v4: {e}"));
                }
                if let Some(p6) = primary_v6 {
                    let _ = set_static_dns(name, "ipv6", p6, secondary_v6);
                }
            }
        }
        DnsProfileSpec::Custom {
            primary_v4,
            secondary_v4,
            primary_v6,
            secondary_v6,
        } => {
            for name in &names {
                if let Some(ref p4) = primary_v4 {
                    if let Err(e) = set_static_dns(name, "ipv4", p4, secondary_v4.as_deref()) {
                        errors.push(format!("{name}/v4: {e}"));
                    }
                }
                if let Some(ref p6) = primary_v6 {
                    if let Err(e) = set_static_dns(name, "ipv6", p6, secondary_v6.as_deref()) {
                        errors.push(format!("{name}/v6: {e}"));
                    }
                }
            }
        }
    }

    // Only fail when every interface attempt failed.
    if !errors.is_empty() && errors.len() >= names.len() {
        return Err(DomainError::ProviderError(format!(
            "所有接口 DNS 设置失败: {}",
            errors.join(" || ")
        )));
    }
    Ok(())
}

fn set_static_dns(
    name: &str,
    family: &str, // "ipv4" | "ipv6"
    primary: &str,
    secondary: Option<&str>,
) -> Result<(), DomainError> {
    run_netsh(&[
        "interface",
        family,
        "set",
        "dnsservers",
        &format!("name={name}"),
        "source=static",
        &format!("address={primary}"),
        "register=primary",
        "validate=no",
    ])?;
    if let Some(sec) = secondary {
        let _ = run_netsh(&[
            "interface",
            family,
            "add",
            "dnsservers",
            &format!("name={name}"),
            &format!("address={sec}"),
            "index=2",
            "validate=no",
        ]);
    }
    Ok(())
}

pub fn dns_profile_summary() -> String {
    let names = ethernet_iface_names();
    if names.is_empty() {
        return "dns_profile: interfaces=(none)".into();
    }
    let mut parts = Vec::new();
    for name in names.iter().take(6) {
        let cfg4 =
            run_netsh(&["interface", "ipv4", "show", "dnsservers", name]).unwrap_or_default();
        let cfg6 =
            run_netsh(&["interface", "ipv6", "show", "dnsservers", name]).unwrap_or_default();
        let mut dns = Vec::new();
        for line in cfg4.lines().chain(cfg6.lines()) {
            for token in line.split_whitespace() {
                if validate_ipv4(token).is_ok()
                    || crate::dns_profile::validate_ipv6(token).is_ok()
                {
                    dns.push(token.to_string());
                }
            }
        }
        parts.push(format!(
            "{}:[{}]",
            name,
            if dns.is_empty() {
                "dhcp_or_none".to_string()
            } else {
                dns.join(",")
            }
        ));
    }
    format!("dns_profile: {}", parts.join(" || "))
}

/// Dial-up commands: refresh | connect: | connect_auth: | hangup: | disconnect
pub fn apply_dialup_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return Ok(());
    }
    if c.eq_ignore_ascii_case("disconnect") {
        return vpn_hangup(None);
    }
    if let Some(name) = c.strip_prefix("hangup:") {
        return vpn_hangup(Some(name.trim()));
    }
    if let Some(rest) = c.strip_prefix("connect_auth:") {
        let parts: Vec<&str> = rest.split('\u{1f}').collect();
        if parts.len() < 3 {
            return Err(DomainError::ValidationFailed(
                "connect_auth 格式为 connect_auth:名称<US>用户名<US>密码".into(),
            ));
        }
        return vpn_connect(parts[0].trim(), Some(parts[1].trim()), Some(parts[2].trim()));
    }
    if let Some(name) = c.strip_prefix("connect:") {
        let name = name.trim();
        if name.is_empty() {
            return Err(DomainError::ValidationFailed("connect: 后需要拨号条目名称".into()));
        }
        return vpn_connect(name, None, None);
    }
    Err(DomainError::ValidationFailed(format!(
        "未知拨号命令 '{c}'（支持 connect: / connect_auth: / hangup: / disconnect）"
    )))
}
