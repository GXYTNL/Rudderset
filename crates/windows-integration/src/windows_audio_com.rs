//! Core Audio default-endpoint selection via IMMDeviceEnumerator + IPolicyConfig.
//! IPolicyConfig is undocumented but widely used; we still surface honest errors.

use new_settings_domain::DomainError;
use std::ptr;
use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::S_OK;
use windows_sys::Win32::Media::Audio::{
    eCapture, eCommunications, eConsole, eMultimedia, eRender, EDataFlow, ERole, DEVICE_STATE_ACTIVE,
    MMDeviceEnumerator,
};
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};

const IID_IMMDEVICE_ENUMERATOR: GUID =
    GUID::from_u128(0xa95664d2_9614_4f35_a746_de8db63617e6);
const CLSID_POLICY_CONFIG: GUID =
    GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
const IID_IPOLICY_CONFIG: GUID =
    GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
const PKEY_DEVICE_FRIENDLY_NAME_FMTID: GUID =
    GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0);
/// Endpoint FxProperties bag used by mmsys "Allow exclusive mode" checkboxes.
const PKEY_ENDPOINT_EXCLUSIVE_FMTID: GUID =
    GUID::from_u128(0xb3f8fa53_0004_438e_9003_51a46e139bfc);
const PKEY_EXCLUSIVE_ALLOW_PID: u32 = 3;
const PKEY_EXCLUSIVE_PRIORITY_PID: u32 = 4;
/// PKEY_AudioEndpoint_Disable_SysFx
const PKEY_DISABLE_SYSFX_FMTID: GUID =
    GUID::from_u128(0x1da5d803_d492_4edd_8c23_e0c0ffee7f0e);
const PKEY_DISABLE_SYSFX_PID: u32 = 5;
/// PKEY_AudioEndpoint_SpatialAudioFormat
const PKEY_SPATIAL_FMTID: GUID =
    GUID::from_u128(0xe4870e26_3cc5_4cd2_ba46_ca0a9a70ed04);
const PKEY_SPATIAL_PID: u32 = 0;
/// Windows Sonic for Headphones
const SPATIAL_WINDOWS_SONIC: GUID =
    GUID::from_u128(0x3381714a_baef_49c3_b41f_28785a8b5f44);
const GUID_NULL: GUID = GUID::from_u128(0);
const VT_UI4: u16 = 19;
const VT_CLSID: u16 = 72;

#[repr(C)]
struct PropertyKey {
    fmtid: GUID,
    pid: u32,
}

#[repr(C)]
struct PropVariant {
    vt: u16,
    w_reserved1: u16,
    w_reserved2: u16,
    w_reserved3: u16,
    data: usize,
    data2: usize,
}

const VT_LPWSTR: u16 = 31;

#[repr(C)]
struct IUnknownVtbl {
    query_interface: unsafe extern "system" fn(*mut core::ffi::c_void, *const GUID, *mut *mut core::ffi::c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
    release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
}

#[repr(C)]
struct IMMDeviceEnumeratorVtbl {
    base: IUnknownVtbl,
    enum_audio_endpoints: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        EDataFlow,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    get_default_audio_endpoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        EDataFlow,
        ERole,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    get_device: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_sys::core::PCWSTR,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    // remaining methods unused
    _register: usize,
    _unregister: usize,
}

#[repr(C)]
struct IMMDeviceCollectionVtbl {
    base: IUnknownVtbl,
    get_count: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> HRESULT,
    item: unsafe extern "system" fn(*mut core::ffi::c_void, u32, *mut *mut core::ffi::c_void) -> HRESULT,
}

#[repr(C)]
struct IMMDeviceVtbl {
    base: IUnknownVtbl,
    activate: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const GUID,
        u32,
        *mut PropVariant,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    open_property_store: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u32,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    get_id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_sys::core::PWSTR,
    ) -> HRESULT,
    get_state: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> HRESULT,
}

#[repr(C)]
struct IPropertyStoreVtbl {
    base: IUnknownVtbl,
    get_count: usize,
    get_at: usize,
    get_value: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const PropertyKey,
        *mut PropVariant,
    ) -> HRESULT,
    set_value: usize,
    commit: usize,
}

/// IPolicyConfig vtable (undocumented). SetDefaultEndpoint is slot 13 after IUnknown.
#[repr(C)]
struct IPolicyConfigVtbl {
    base: IUnknownVtbl,
    _get_mix_format: usize,
    _get_device_format: usize,
    _reset_device_format: usize,
    _set_device_format: usize,
    _get_processing_period: usize,
    _set_processing_period: usize,
    get_share_mode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_sys::core::PCWSTR,
        *mut i32,
    ) -> HRESULT,
    set_share_mode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_sys::core::PCWSTR,
        i32,
    ) -> HRESULT,
    get_property_value: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_sys::core::PCWSTR,
        *const PropertyKey,
        *mut PropVariant,
    ) -> HRESULT,
    set_property_value: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_sys::core::PCWSTR,
        *const PropertyKey,
        *const PropVariant,
    ) -> HRESULT,
    set_default_endpoint: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_sys::core::PCWSTR,
        ERole,
    ) -> HRESULT,
    _set_endpoint_visibility: usize,
}

struct ComGuard(bool);
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn init_com() -> Result<ComGuard, DomainError> {
    let hr = unsafe { CoInitializeEx(ptr::null(), COINIT_MULTITHREADED as u32) };
    // S_OK (0) or S_FALSE (1) both OK; RPC_E_CHANGED_MODE = 0x80010106
    if hr == S_OK || hr == 1 {
        Ok(ComGuard(true))
    } else if hr as u32 == 0x80010106 {
        Ok(ComGuard(false))
    } else {
        Err(DomainError::ProviderError(format!(
            "CoInitializeEx 失败 HRESULT=0x{hr:08X}"
        )))
    }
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
        let len = tmp.iter().position(|&c| c == 0).unwrap_or(tmp.len());
        String::from_utf16_lossy(&tmp[..len])
    }
}

unsafe fn release(obj: *mut core::ffi::c_void) {
    if !obj.is_null() {
        let vtbl = *(obj as *const *const IUnknownVtbl);
        ((*vtbl).release)(obj);
    }
}

unsafe fn device_id(dev: *mut core::ffi::c_void) -> Result<String, DomainError> {
    let vtbl = *(dev as *const *const IMMDeviceVtbl);
    let mut id_ptr: windows_sys::core::PWSTR = ptr::null_mut();
    let hr = ((*vtbl).get_id)(dev, &mut id_ptr);
    if hr != S_OK || id_ptr.is_null() {
        return Err(DomainError::ProviderError(format!(
            "IMMDevice::GetId 失败 HRESULT=0x{hr:08X}"
        )));
    }
    let s = from_pwstr(id_ptr);
    windows_sys::Win32::System::Com::CoTaskMemFree(id_ptr as *const _);
    Ok(s)
}

unsafe fn device_name(dev: *mut core::ffi::c_void) -> String {
    let vtbl = *(dev as *const *const IMMDeviceVtbl);
    // STGM_READ = 0
    let mut store: *mut core::ffi::c_void = ptr::null_mut();
    let hr = ((*vtbl).open_property_store)(dev, 0, &mut store);
    if hr != S_OK || store.is_null() {
        return String::new();
    }
    let svtbl = *(store as *const *const IPropertyStoreVtbl);
    let key = PropertyKey {
        fmtid: PKEY_DEVICE_FRIENDLY_NAME_FMTID,
        pid: 14,
    };
    let mut pv: PropVariant = std::mem::zeroed();
    let hr = ((*svtbl).get_value)(store, &key, &mut pv);
    let name = if hr == S_OK && pv.vt == VT_LPWSTR {
        from_pwstr(pv.data as windows_sys::core::PWSTR)
    } else {
        String::new()
    };
    // Best-effort clear
    if pv.vt == VT_LPWSTR && pv.data != 0 {
        windows_sys::Win32::System::Com::CoTaskMemFree(pv.data as *const _);
    }
    release(store);
    name
}

unsafe fn default_id(
    enumerator: *mut core::ffi::c_void,
    flow: EDataFlow,
) -> Option<String> {
    default_id_for_role(enumerator, flow, eMultimedia)
}

unsafe fn default_id_for_role(
    enumerator: *mut core::ffi::c_void,
    flow: EDataFlow,
    role: ERole,
) -> Option<String> {
    let vtbl = *(enumerator as *const *const IMMDeviceEnumeratorVtbl);
    let mut dev: *mut core::ffi::c_void = ptr::null_mut();
    let hr = ((*vtbl).get_default_audio_endpoint)(enumerator, flow, role, &mut dev);
    if hr != S_OK || dev.is_null() {
        return None;
    }
    let id = device_id(dev).ok();
    release(dev);
    id
}

unsafe fn list_flow(
    enumerator: *mut core::ffi::c_void,
    flow: EDataFlow,
) -> Result<Vec<(String, String)>, DomainError> {
    let vtbl = *(enumerator as *const *const IMMDeviceEnumeratorVtbl);
    let mut coll: *mut core::ffi::c_void = ptr::null_mut();
    let hr = ((*vtbl).enum_audio_endpoints)(enumerator, flow, DEVICE_STATE_ACTIVE, &mut coll);
    if hr != S_OK || coll.is_null() {
        return Err(DomainError::ProviderError(format!(
            "EnumAudioEndpoints 失败 HRESULT=0x{hr:08X}"
        )));
    }
    let cvtbl = *(coll as *const *const IMMDeviceCollectionVtbl);
    let mut count: u32 = 0;
    let hr = ((*cvtbl).get_count)(coll, &mut count);
    if hr != S_OK {
        release(coll);
        return Err(DomainError::ProviderError(format!(
            "IMMDeviceCollection::GetCount 失败 HRESULT=0x{hr:08X}"
        )));
    }
    let mut out = Vec::new();
    for i in 0..count {
        let mut dev: *mut core::ffi::c_void = ptr::null_mut();
        let hr = ((*cvtbl).item)(coll, i, &mut dev);
        if hr != S_OK || dev.is_null() {
            continue;
        }
        let id = device_id(dev).unwrap_or_default();
        let name = device_name(dev);
        if !id.is_empty() {
            out.push((
                if name.is_empty() { id.clone() } else { name },
                id,
            ));
        }
        release(dev);
    }
    release(coll);
    Ok(out)
}

fn create_enumerator() -> Result<(*mut core::ffi::c_void, ComGuard), DomainError> {
    let guard = init_com()?;
    let mut enumerator: *mut core::ffi::c_void = ptr::null_mut();
    let hr = unsafe {
        CoCreateInstance(
            &MMDeviceEnumerator,
            ptr::null_mut(),
            CLSCTX_ALL,
            &IID_IMMDEVICE_ENUMERATOR,
            &mut enumerator,
        )
    };
    if hr != S_OK || enumerator.is_null() {
        return Err(DomainError::ProviderError(format!(
            "CoCreateInstance(MMDeviceEnumerator) 失败 HRESULT=0x{hr:08X}"
        )));
    }
    Ok((enumerator, guard))
}

pub fn audio_endpoints_summary() -> String {
    match create_enumerator() {
        Ok((enumerator, _guard)) => unsafe {
            let outs = list_flow(enumerator, eRender).unwrap_or_default();
            let inns = list_flow(enumerator, eCapture).unwrap_or_default();
            let def_out = default_id(enumerator, eRender).unwrap_or_default();
            let def_in = default_id(enumerator, eCapture).unwrap_or_default();
            let comms_out = default_id_for_role(enumerator, eRender, eCommunications).unwrap_or_default();
            let comms_in = default_id_for_role(enumerator, eCapture, eCommunications).unwrap_or_default();
            let exclusive = read_exclusive_props(&def_out).unwrap_or((0, 0));
            let disable_sysex = read_u32_prop(&def_out, &PKEY_DISABLE_SYSFX_FMTID, PKEY_DISABLE_SYSFX_PID)
                .unwrap_or(0);
            let spatial = read_spatial_label(&def_out);
            let share_mode = read_share_mode(&def_out)
                .map(|m| if m == 1 { "exclusive" } else { "shared" })
                .unwrap_or("unknown");
            release(enumerator);
            let fmt = |items: &[(String, String)], def: &str| {
                items
                    .iter()
                    .map(|(n, id)| {
                        if !def.is_empty() && id == def {
                            format!("{n}*")
                        } else {
                            n.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("||")
            };
            format!(
                "audio out={} ; in={} ; default_out_id={} ; default_in_id={} ; comms_out={} ; comms_in={} ; exclusive_allow={} ; exclusive_priority={} ; disable_sysex={} ; spatial={} ; share_mode={}",
                if outs.is_empty() { "(none)".into() } else { fmt(&outs, &def_out) },
                if inns.is_empty() { "(none)".into() } else { fmt(&inns, &def_in) },
                def_out,
                def_in,
                if outs.is_empty() { "(none)".into() } else { fmt(&outs, &comms_out) },
                if inns.is_empty() { "(none)".into() } else { fmt(&inns, &comms_in) },
                exclusive.0,
                exclusive.1,
                disable_sysex,
                spatial,
                share_mode
            )
        },
        Err(e) => format!("audio: com_unavailable ({e})"),
    }
}

fn create_policy() -> Result<*mut core::ffi::c_void, DomainError> {
    let mut policy: *mut core::ffi::c_void = ptr::null_mut();
    let hr = unsafe {
        CoCreateInstance(
            &CLSID_POLICY_CONFIG,
            ptr::null_mut(),
            CLSCTX_ALL,
            &IID_IPOLICY_CONFIG,
            &mut policy,
        )
    };
    if hr != S_OK || policy.is_null() {
        return Err(DomainError::ProviderError(format!(
            "CoCreateInstance(IPolicyConfig) 失败 HRESULT=0x{hr:08X}"
        )));
    }
    Ok(policy)
}

fn read_share_mode(device_id: &str) -> Option<i32> {
    if device_id.is_empty() {
        return None;
    }
    let policy = create_policy().ok()?;
    unsafe {
        let pvtbl = *(policy as *const *const IPolicyConfigVtbl);
        let id_w = name_to_wide(device_id);
        let mut mode: i32 = 0;
        let hr = ((*pvtbl).get_share_mode)(policy, id_w.as_ptr(), &mut mode);
        release(policy);
        if hr == S_OK { Some(mode) } else { None }
    }
}

fn read_u32_prop(device_id: &str, fmtid: &GUID, pid: u32) -> Option<u32> {
    if device_id.is_empty() {
        return None;
    }
    let policy = create_policy().ok()?;
    unsafe {
        let pvtbl = *(policy as *const *const IPolicyConfigVtbl);
        let id_w = name_to_wide(device_id);
        let key = PropertyKey { fmtid: *fmtid, pid };
        let mut pv: PropVariant = std::mem::zeroed();
        let hr = ((*pvtbl).get_property_value)(policy, id_w.as_ptr(), &key, &mut pv);
        release(policy);
        if hr == S_OK && pv.vt == VT_UI4 { Some(pv.data as u32) } else { None }
    }
}

fn read_exclusive_props(device_id: &str) -> Option<(u32, u32)> {
    let allow = read_u32_prop(device_id, &PKEY_ENDPOINT_EXCLUSIVE_FMTID, PKEY_EXCLUSIVE_ALLOW_PID)?;
    let priority = read_u32_prop(device_id, &PKEY_ENDPOINT_EXCLUSIVE_FMTID, PKEY_EXCLUSIVE_PRIORITY_PID).unwrap_or(0);
    Some((allow, priority))
}

fn guid_to_string(g: &GUID) -> String {
    format!(
        "{{{:08X}-{:04X}-{:04X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}}}",
        g.data1, g.data2, g.data3,
        g.data4[0], g.data4[1], g.data4[2], g.data4[3], g.data4[4], g.data4[5], g.data4[6], g.data4[7]
    )
}

fn read_spatial_label(device_id: &str) -> String {
    if device_id.is_empty() {
        return "unknown".into();
    }
    let policy = match create_policy() {
        Ok(p) => p,
        Err(_) => return "unknown".into(),
    };
    unsafe {
        let pvtbl = *(policy as *const *const IPolicyConfigVtbl);
        let id_w = name_to_wide(device_id);
        let key = PropertyKey { fmtid: PKEY_SPATIAL_FMTID, pid: PKEY_SPATIAL_PID };
        let mut pv: PropVariant = std::mem::zeroed();
        let hr = ((*pvtbl).get_property_value)(policy, id_w.as_ptr(), &key, &mut pv);
        release(policy);
        if hr != S_OK {
            return "unknown".into();
        }
        if pv.vt == VT_CLSID && pv.data != 0 {
            let g = *(pv.data as *const GUID);
            windows_sys::Win32::System::Com::CoTaskMemFree(pv.data as *const _);
            if g.data1 == 0 && g.data2 == 0 && g.data3 == 0 && g.data4.iter().all(|&b| b == 0) {
                return "off".into();
            }
            if g.data1 == SPATIAL_WINDOWS_SONIC.data1
                && g.data2 == SPATIAL_WINDOWS_SONIC.data2
                && g.data3 == SPATIAL_WINDOWS_SONIC.data3
                && g.data4 == SPATIAL_WINDOWS_SONIC.data4
            {
                return "windows_sonic".into();
            }
            return format!("guid:{}", guid_to_string(&g));
        }
        "off".into()
    }
}

fn write_u32_prop(device_id: &str, fmtid: &GUID, pid: u32, value: u32) -> Result<(), DomainError> {
    if device_id.is_empty() {
        return Err(DomainError::ValidationFailed("默认音频输出设备未知，无法写入属性".into()));
    }
    let policy = create_policy()?;
    unsafe {
        let pvtbl = *(policy as *const *const IPolicyConfigVtbl);
        let id_w = name_to_wide(device_id);
        let key = PropertyKey { fmtid: *fmtid, pid };
        let mut pv: PropVariant = std::mem::zeroed();
        pv.vt = VT_UI4;
        pv.data = value as usize;
        let hr = ((*pvtbl).set_property_value)(policy, id_w.as_ptr(), &key, &pv);
        release(policy);
        if hr != S_OK {
            return Err(DomainError::ProviderError(format!(
                "IPolicyConfig::SetPropertyValue 失败 HRESULT=0x{hr:08X}"
            )));
        }
    }
    Ok(())
}

fn write_spatial(device_id: &str, label: &str) -> Result<(), DomainError> {
    if device_id.is_empty() {
        return Err(DomainError::ValidationFailed("默认音频输出设备未知，无法设置空间音效".into()));
    }
    let guid = match label {
        "off" | "none" | "disabled" => GUID_NULL,
        "windows_sonic" | "sonic" => SPATIAL_WINDOWS_SONIC,
        other => {
            return Err(DomainError::ValidationFailed(format!(
                "不支持的空间音效 '{other}'（支持 off / windows_sonic；其它已安装格式请在系统页选择）"
            )));
        }
    };
    let policy = create_policy()?;
    unsafe {
        let pvtbl = *(policy as *const *const IPolicyConfigVtbl);
        let id_w = name_to_wide(device_id);
        let key = PropertyKey { fmtid: PKEY_SPATIAL_FMTID, pid: PKEY_SPATIAL_PID };
        let mut boxed = Box::new(guid);
        let mut pv: PropVariant = std::mem::zeroed();
        pv.vt = VT_CLSID;
        pv.data = &mut *boxed as *mut GUID as usize;
        let hr = ((*pvtbl).set_property_value)(policy, id_w.as_ptr(), &key, &pv);
        drop(boxed);
        release(policy);
        if hr != S_OK {
            return Err(DomainError::ProviderError(format!(
                "设置空间音效失败 HRESULT=0x{hr:08X}"
            )));
        }
    }
    let got = read_spatial_label(device_id);
    let expect = match label {
        "none" | "disabled" => "off",
        "sonic" => "windows_sonic",
        other => other,
    };
    if expect == "windows_sonic" && got != "windows_sonic" {
        return Err(DomainError::ProviderError(format!(
            "空间音效回读不匹配：wrote={expect} read={got}"
        )));
    }
    if expect == "off" && got != "off" && got != "unknown" {
        return Err(DomainError::ProviderError(format!(
            "空间音效回读不匹配：wrote={expect} read={got}"
        )));
    }
    Ok(())
}

fn resolve_default_output_id() -> Result<String, DomainError> {
    let (enumerator, _guard) = create_enumerator()?;
    unsafe {
        let id = default_id(enumerator, eRender).unwrap_or_default();
        release(enumerator);
        if id.is_empty() {
            Err(DomainError::ProviderError("无法解析当前默认输出端点".into()))
        } else {
            Ok(id)
        }
    }
}

fn set_default_by_name_roles(flow: EDataFlow, name: &str, roles: &[ERole]) -> Result<(), DomainError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(DomainError::ValidationFailed("默认音频设备名称不能为空".into()));
    }
    let (enumerator, _guard) = create_enumerator()?;
    unsafe {
        let items = list_flow(enumerator, flow)?;
        let matched = items
            .iter()
            .find(|(n, id)| n.eq_ignore_ascii_case(name) || id == name)
            .cloned();
        let Some((_, device_id)) = matched else {
            release(enumerator);
            let known = items.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(", ");
            return Err(DomainError::ValidationFailed(format!(
                "未找到音频设备 '{name}'。已知: {known}"
            )));
        };
        let policy = match create_policy() {
            Ok(p) => p,
            Err(e) => { release(enumerator); return Err(e); }
        };
        let pvtbl = *(policy as *const *const IPolicyConfigVtbl);
        let id_w: Vec<u16> = name_to_wide(&device_id);
        for &role in roles {
            let hr = ((*pvtbl).set_default_endpoint)(policy, id_w.as_ptr(), role);
            if hr != S_OK {
                release(policy);
                release(enumerator);
                return Err(DomainError::ProviderError(format!(
                    "IPolicyConfig::SetDefaultEndpoint 失败 HRESULT=0x{hr:08X}"
                )));
            }
        }
        release(policy);
        release(enumerator);
        Ok(())
    }
}

fn set_default_by_name(flow: EDataFlow, name: &str) -> Result<(), DomainError> {
    set_default_by_name_roles(flow, name, &[eConsole, eMultimedia])
}

fn name_to_wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn set_default_output(name: &str) -> Result<(), DomainError> {
    set_default_by_name(eRender, name)
}

pub fn set_default_input(name: &str) -> Result<(), DomainError> {
    set_default_by_name(eCapture, name)
}

pub fn set_default_communications_output(name: &str) -> Result<(), DomainError> {
    set_default_by_name_roles(eRender, name, &[eCommunications])
}

pub fn set_default_communications_input(name: &str) -> Result<(), DomainError> {
    set_default_by_name_roles(eCapture, name, &[eCommunications])
}

pub fn set_exclusive_allow(on: bool) -> Result<(), DomainError> {
    let id = resolve_default_output_id()?;
    write_u32_prop(&id, &PKEY_ENDPOINT_EXCLUSIVE_FMTID, PKEY_EXCLUSIVE_ALLOW_PID, if on { 1 } else { 0 })?;
    match read_u32_prop(&id, &PKEY_ENDPOINT_EXCLUSIVE_FMTID, PKEY_EXCLUSIVE_ALLOW_PID) {
        Some(v) if (v != 0) == on => Ok(()),
        Some(v) => Err(DomainError::ProviderError(format!(
            "独占模式允许回读不匹配：wrote={} read={v}", if on { 1 } else { 0 }
        ))),
        None => Err(DomainError::ProviderError("独占模式允许已写入但无法回读确认".into())),
    }
}

pub fn set_exclusive_priority(on: bool) -> Result<(), DomainError> {
    let id = resolve_default_output_id()?;
    write_u32_prop(&id, &PKEY_ENDPOINT_EXCLUSIVE_FMTID, PKEY_EXCLUSIVE_PRIORITY_PID, if on { 1 } else { 0 })?;
    match read_u32_prop(&id, &PKEY_ENDPOINT_EXCLUSIVE_FMTID, PKEY_EXCLUSIVE_PRIORITY_PID) {
        Some(v) if (v != 0) == on => Ok(()),
        Some(v) => Err(DomainError::ProviderError(format!(
            "独占模式优先级回读不匹配：wrote={} read={v}", if on { 1 } else { 0 }
        ))),
        None => Err(DomainError::ProviderError("独占模式优先级已写入但无法回读确认".into())),
    }
}

pub fn set_disable_enhancements(disable: bool) -> Result<(), DomainError> {
    let id = resolve_default_output_id()?;
    write_u32_prop(&id, &PKEY_DISABLE_SYSFX_FMTID, PKEY_DISABLE_SYSFX_PID, if disable { 1 } else { 0 })?;
    match read_u32_prop(&id, &PKEY_DISABLE_SYSFX_FMTID, PKEY_DISABLE_SYSFX_PID) {
        Some(v) if (v != 0) == disable => Ok(()),
        Some(v) => Err(DomainError::ProviderError(format!(
            "禁用音频增强回读不匹配：wrote={} read={v}", if disable { 1 } else { 0 }
        ))),
        None => Err(DomainError::ProviderError("禁用音频增强已写入但无法回读确认".into())),
    }
}

pub fn set_spatial_sound(label: &str) -> Result<(), DomainError> {
    let id = resolve_default_output_id()?;
    write_spatial(&id, label.trim())
}

// -------------------- Per-app volume mixer (IAudioSessionManager2) --------------------

const IID_IAUDIO_SESSION_MANAGER2: GUID =
    GUID::from_u128(0x77aa99a0_1bd6_484f_8bc7_2c654c9a9b6f);
const IID_IAUDIO_SESSION_CONTROL2: GUID =
    GUID::from_u128(0xbfb7ff88_7239_4fc9_8fa2_07c950be9c6d);
const IID_ISIMPLE_AUDIO_VOLUME: GUID =
    GUID::from_u128(0x87ce5498_68d6_44e5_9215_6da47ef883d8);

#[repr(C)]
struct IAudioSessionManager2Vtbl {
    base: IUnknownVtbl,
    _get_audio_session_control: usize,
    _get_simple_audio_volume: usize,
    get_session_enumerator: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    // remaining notification methods unused
    _register_session_notification: usize,
    _unregister_session_notification: usize,
    _register_duck_notification: usize,
    _unregister_duck_notification: usize,
}

#[repr(C)]
struct IAudioSessionEnumeratorVtbl {
    base: IUnknownVtbl,
    get_count: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> HRESULT,
    get_session: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        i32,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
}

#[repr(C)]
struct IAudioSessionControl2Vtbl {
    base: IUnknownVtbl,
    get_state: usize,
    get_display_name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut windows_sys::core::PWSTR,
    ) -> HRESULT,
    _set_display_name: usize,
    _get_icon_path: usize,
    _set_icon_path: usize,
    _get_grouping_param: usize,
    _set_grouping_param: usize,
    _register_audio_session_notification: usize,
    _unregister_audio_session_notification: usize,
    _get_session_identifier: usize,
    _get_session_instance_identifier: usize,
    get_process_id: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> HRESULT,
    is_system_sounds_session: unsafe extern "system" fn(*mut core::ffi::c_void) -> HRESULT,
    _set_ducking_preference: usize,
}

#[repr(C)]
struct ISimpleAudioVolumeVtbl {
    base: IUnknownVtbl,
    set_master_volume: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        f32,
        *const GUID,
    ) -> HRESULT,
    get_master_volume: unsafe extern "system" fn(*mut core::ffi::c_void, *mut f32) -> HRESULT,
    set_mute: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        i32,
        *const GUID,
    ) -> HRESULT,
    get_mute: unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> HRESULT,
}

unsafe fn query_interface(
    obj: *mut core::ffi::c_void,
    iid: &GUID,
) -> Result<*mut core::ffi::c_void, DomainError> {
    let vtbl = *(obj as *const *const IUnknownVtbl);
    let mut out: *mut core::ffi::c_void = ptr::null_mut();
    let hr = ((*vtbl).query_interface)(obj, iid, &mut out);
    if hr != S_OK || out.is_null() {
        return Err(DomainError::ProviderError(format!(
            "QueryInterface 失败 HRESULT=0x{hr:08X}"
        )));
    }
    Ok(out)
}

unsafe fn activate_session_manager(
    device: *mut core::ffi::c_void,
) -> Result<*mut core::ffi::c_void, DomainError> {
    let vtbl = *(device as *const *const IMMDeviceVtbl);
    let mut mgr: *mut core::ffi::c_void = ptr::null_mut();
    let hr = ((*vtbl).activate)(
        device,
        &IID_IAUDIO_SESSION_MANAGER2,
        CLSCTX_ALL,
        ptr::null_mut(),
        &mut mgr,
    );
    if hr != S_OK || mgr.is_null() {
        return Err(DomainError::ProviderError(format!(
            "IMMDevice::Activate(IAudioSessionManager2) 失败 HRESULT=0x{hr:08X}"
        )));
    }
    Ok(mgr)
}

unsafe fn session_display_name(ctrl2: *mut core::ffi::c_void) -> String {
    let vtbl = *(ctrl2 as *const *const IAudioSessionControl2Vtbl);
    let mut p: windows_sys::core::PWSTR = ptr::null_mut();
    let hr = ((*vtbl).get_display_name)(ctrl2, &mut p);
    if hr != S_OK || p.is_null() {
        return String::new();
    }
    let name = from_pwstr(p);
    windows_sys::Win32::System::Com::CoTaskMemFree(p as *const _);
    // Shell resource paths like "@%SystemRoot%\System32\..." are not useful in UI.
    if name.starts_with('@') || name.is_empty() {
        String::new()
    } else {
        name
    }
}

unsafe fn read_one_session(
    session_ctrl: *mut core::ffi::c_void,
) -> Option<crate::volume_mixer_format::MixerSession> {
    let ctrl2 = query_interface(session_ctrl, &IID_IAUDIO_SESSION_CONTROL2).ok()?;
    let vol = query_interface(session_ctrl, &IID_ISIMPLE_AUDIO_VOLUME).ok();
    let vtbl = *(ctrl2 as *const *const IAudioSessionControl2Vtbl);
    let mut pid: u32 = 0;
    let _ = ((*vtbl).get_process_id)(ctrl2, &mut pid);
    let is_system = ((*vtbl).is_system_sounds_session)(ctrl2) == S_OK;
    let mut name = session_display_name(ctrl2);
    if name.is_empty() {
        if is_system || pid == 0 {
            name = "SystemSounds".into();
        } else {
            name = format!("pid:{pid}");
        }
    }
    let (level, muted) = if let Some(vol_obj) = vol {
        let vvtbl = *(vol_obj as *const *const ISimpleAudioVolumeVtbl);
        let mut f: f32 = 1.0;
        let mut m: i32 = 0;
        let _ = ((*vvtbl).get_master_volume)(vol_obj, &mut f);
        let _ = ((*vvtbl).get_mute)(vol_obj, &mut m);
        release(vol_obj);
        let pct = ((f.clamp(0.0, 1.0) * 100.0).round() as u32).min(100);
        (pct, m != 0)
    } else {
        (100, false)
    };
    release(ctrl2);
    Some(crate::volume_mixer_format::MixerSession {
        pid,
        name,
        vol: level,
        mute: muted,
    })
}

fn list_mixer_sessions() -> Result<Vec<crate::volume_mixer_format::MixerSession>, DomainError> {
    let (enumerator, _guard) = create_enumerator()?;
    unsafe {
        let vtbl = *(enumerator as *const *const IMMDeviceEnumeratorVtbl);
        let mut device: *mut core::ffi::c_void = ptr::null_mut();
        let hr = ((*vtbl).get_default_audio_endpoint)(enumerator, eRender, eMultimedia, &mut device);
        if hr != S_OK || device.is_null() {
            release(enumerator);
            return Err(DomainError::ProviderError(format!(
                "GetDefaultAudioEndpoint(eRender) 失败 HRESULT=0x{hr:08X}"
            )));
        }
        let mgr = match activate_session_manager(device) {
            Ok(m) => m,
            Err(e) => {
                release(device);
                release(enumerator);
                return Err(e);
            }
        };
        let mvtbl = *(mgr as *const *const IAudioSessionManager2Vtbl);
        let mut enumerator_sess: *mut core::ffi::c_void = ptr::null_mut();
        let hr = ((*mvtbl).get_session_enumerator)(mgr, &mut enumerator_sess);
        if hr != S_OK || enumerator_sess.is_null() {
            release(mgr);
            release(device);
            release(enumerator);
            return Err(DomainError::ProviderError(format!(
                "GetSessionEnumerator 失败 HRESULT=0x{hr:08X}"
            )));
        }
        let evtbl = *(enumerator_sess as *const *const IAudioSessionEnumeratorVtbl);
        let mut count: i32 = 0;
        let hr = ((*evtbl).get_count)(enumerator_sess, &mut count);
        if hr != S_OK {
            release(enumerator_sess);
            release(mgr);
            release(device);
            release(enumerator);
            return Err(DomainError::ProviderError(format!(
                "IAudioSessionEnumerator::GetCount 失败 HRESULT=0x{hr:08X}"
            )));
        }
        let mut sessions = Vec::new();
        for i in 0..count.max(0) {
            let mut ctrl: *mut core::ffi::c_void = ptr::null_mut();
            let hr = ((*evtbl).get_session)(enumerator_sess, i, &mut ctrl);
            if hr != S_OK || ctrl.is_null() {
                continue;
            }
            if let Some(s) = read_one_session(ctrl) {
                sessions.push(s);
            }
            release(ctrl);
        }
        release(enumerator_sess);
        release(mgr);
        release(device);
        release(enumerator);
        // Prefer a stable order: SystemSounds first, then by name/pid.
        sessions.sort_by(|a, b| {
            match (a.pid == 0, b.pid == 0) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase())
                    .then(a.pid.cmp(&b.pid)),
            }
        });
        Ok(sessions)
    }
}

pub fn volume_mixer_summary() -> String {
    match list_mixer_sessions() {
        Ok(sessions) => crate::volume_mixer_format::format_mixer_summary(&sessions),
        Err(e) => format!("mixer: unavailable ({e})"),
    }
}

unsafe fn with_session_volume<F>(pid: u32, mut f: F) -> Result<(), DomainError>
where
    F: FnMut(*mut core::ffi::c_void) -> Result<(), DomainError>,
{
    let sessions_probe = list_mixer_sessions()?;
    if crate::volume_mixer_format::find_session(&sessions_probe, pid).is_none() {
        return Err(DomainError::ValidationFailed(format!(
            "音量混合器中没有 pid={pid} 的会话"
        )));
    }
    let (enumerator, _guard) = create_enumerator()?;
    let vtbl = *(enumerator as *const *const IMMDeviceEnumeratorVtbl);
    let mut device: *mut core::ffi::c_void = ptr::null_mut();
    let hr = ((*vtbl).get_default_audio_endpoint)(enumerator, eRender, eMultimedia, &mut device);
    if hr != S_OK || device.is_null() {
        release(enumerator);
        return Err(DomainError::ProviderError(format!(
            "GetDefaultAudioEndpoint 失败 HRESULT=0x{hr:08X}"
        )));
    }
    let mgr = match activate_session_manager(device) {
        Ok(m) => m,
        Err(e) => {
            release(device);
            release(enumerator);
            return Err(e);
        }
    };
    let mvtbl = *(mgr as *const *const IAudioSessionManager2Vtbl);
    let mut enumerator_sess: *mut core::ffi::c_void = ptr::null_mut();
    let hr = ((*mvtbl).get_session_enumerator)(mgr, &mut enumerator_sess);
    if hr != S_OK || enumerator_sess.is_null() {
        release(mgr);
        release(device);
        release(enumerator);
        return Err(DomainError::ProviderError(format!(
            "GetSessionEnumerator 失败 HRESULT=0x{hr:08X}"
        )));
    }
    let evtbl = *(enumerator_sess as *const *const IAudioSessionEnumeratorVtbl);
    let mut count: i32 = 0;
    let hr = ((*evtbl).get_count)(enumerator_sess, &mut count);
    if hr != S_OK {
        release(enumerator_sess);
        release(mgr);
        release(device);
        release(enumerator);
        return Err(DomainError::ProviderError(format!(
            "GetCount 失败 HRESULT=0x{hr:08X}"
        )));
    }
    let mut last_err: Option<DomainError> = None;
    for i in 0..count.max(0) {
        let mut ctrl: *mut core::ffi::c_void = ptr::null_mut();
        let hr = ((*evtbl).get_session)(enumerator_sess, i, &mut ctrl);
        if hr != S_OK || ctrl.is_null() {
            continue;
        }
        let ctrl2 = match query_interface(ctrl, &IID_IAUDIO_SESSION_CONTROL2) {
            Ok(c) => c,
            Err(e) => {
                last_err = Some(e);
                release(ctrl);
                continue;
            }
        };
        let cvtbl = *(ctrl2 as *const *const IAudioSessionControl2Vtbl);
        let mut spid: u32 = 0;
        let _ = ((*cvtbl).get_process_id)(ctrl2, &mut spid);
        if spid != pid {
            release(ctrl2);
            release(ctrl);
            continue;
        }
        let vol = match query_interface(ctrl, &IID_ISIMPLE_AUDIO_VOLUME) {
            Ok(v) => v,
            Err(e) => {
                last_err = Some(e);
                release(ctrl2);
                release(ctrl);
                continue;
            }
        };
        let res = f(vol);
        release(vol);
        release(ctrl2);
        release(ctrl);
        release(enumerator_sess);
        release(mgr);
        release(device);
        release(enumerator);
        return res;
    }
    release(enumerator_sess);
    release(mgr);
    release(device);
    release(enumerator);
    Err(last_err.unwrap_or_else(|| {
        DomainError::ValidationFailed(format!("未找到可调音量的会话 pid={pid}"))
    }))
}

pub fn set_session_volume(pid: u32, percent: u32) -> Result<(), DomainError> {
    let pct = percent.min(100);
    let level = pct as f32 / 100.0;
    unsafe {
        with_session_volume(pid, |vol| {
            let vtbl = *(vol as *const *const ISimpleAudioVolumeVtbl);
            let hr = ((*vtbl).set_master_volume)(vol, level, ptr::null());
            if hr != S_OK {
                return Err(DomainError::ProviderError(format!(
                    "SetMasterVolume 失败 HRESULT=0x{hr:08X}"
                )));
            }
            let mut got: f32 = -1.0;
            let hr = ((*vtbl).get_master_volume)(vol, &mut got);
            if hr != S_OK {
                return Err(DomainError::ProviderError(format!(
                    "GetMasterVolume 回读失败 HRESULT=0x{hr:08X}"
                )));
            }
            let got_pct = ((got.clamp(0.0, 1.0) * 100.0).round() as u32).min(100);
            if got_pct != pct {
                // Allow 1% tolerance for float rounding.
                if got_pct.abs_diff(pct) > 1 {
                    return Err(DomainError::ProviderError(format!(
                        "会话音量回读不符：写入 {pct} 读到 {got_pct}"
                    )));
                }
            }
            Ok(())
        })
    }
}

pub fn set_session_mute(pid: u32, mute: bool) -> Result<(), DomainError> {
    let want: i32 = if mute { 1 } else { 0 };
    unsafe {
        with_session_volume(pid, |vol| {
            let vtbl = *(vol as *const *const ISimpleAudioVolumeVtbl);
            let hr = ((*vtbl).set_mute)(vol, want, ptr::null());
            if hr != S_OK {
                return Err(DomainError::ProviderError(format!(
                    "SetMute 失败 HRESULT=0x{hr:08X}"
                )));
            }
            let mut got: i32 = -1;
            let hr = ((*vtbl).get_mute)(vol, &mut got);
            if hr != S_OK {
                return Err(DomainError::ProviderError(format!(
                    "GetMute 回读失败 HRESULT=0x{hr:08X}"
                )));
            }
            if (got != 0) != mute {
                return Err(DomainError::ProviderError(format!(
                    "会话静音回读不符：写入 {mute} 读到 {}",
                    got != 0
                )));
            }
            Ok(())
        })
    }
}

pub fn apply_volume_mixer_command(cmd: &str) -> Result<(), DomainError> {
    let c = cmd.trim();
    if c.is_empty() || c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") || c.eq_ignore_ascii_case("list") {
        return Ok(());
    }
    if let Some(rest) = c.strip_prefix("volume:") {
        let mut parts = rest.splitn(2, ':');
        let pid_s = parts.next().unwrap_or("").trim();
        let vol_s = parts.next().unwrap_or("").trim();
        let pid: u32 = pid_s
            .parse()
            .map_err(|_| DomainError::ValidationFailed("volume:<pid>:<0-100> 需要数字 pid".into()))?;
        let vol: u32 = vol_s
            .parse()
            .map_err(|_| DomainError::ValidationFailed("volume:<pid>:<0-100> 需要音量数字".into()))?;
        if vol > 100 {
            return Err(DomainError::ValidationFailed("音量须在 0–100".into()));
        }
        return set_session_volume(pid, vol);
    }
    if let Some(rest) = c.strip_prefix("mute:") {
        let mut parts = rest.splitn(2, ':');
        let pid_s = parts.next().unwrap_or("").trim();
        let mute_s = parts.next().unwrap_or("").trim().to_ascii_lowercase();
        let pid: u32 = pid_s
            .parse()
            .map_err(|_| DomainError::ValidationFailed("mute:<pid>:<0|1> 需要数字 pid".into()))?;
        let mute = matches!(mute_s.as_str(), "1" | "on" | "true" | "mute");
        if !matches!(mute_s.as_str(), "0" | "1" | "on" | "off" | "true" | "false" | "mute" | "unmute") {
            return Err(DomainError::ValidationFailed(
                "mute:<pid>:<0|1> 静音标志无效".into(),
            ));
        }
        return set_session_mute(pid, mute);
    }
    Err(DomainError::ValidationFailed(format!(
        "未知音量混合器命令 '{c}'（支持 refresh、volume:<pid>:<0-100>、mute:<pid>:<0|1>）"
    )))
}
