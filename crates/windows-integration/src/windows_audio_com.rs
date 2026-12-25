//! Core Audio default-endpoint selection via IMMDeviceEnumerator + IPolicyConfig.
//! IPolicyConfig is undocumented but widely used; we still surface honest errors.

use new_settings_domain::DomainError;
use std::ptr;
use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::S_OK;
use windows_sys::Win32::Media::Audio::{
    eCapture, eConsole, eMultimedia, eRender, EDataFlow, ERole, DEVICE_STATE_ACTIVE,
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
    activate: usize,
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
    _get_share_mode: usize,
    _set_share_mode: usize,
    _get_property_value: usize,
    _set_property_value: usize,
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
    let vtbl = *(enumerator as *const *const IMMDeviceEnumeratorVtbl);
    let mut dev: *mut core::ffi::c_void = ptr::null_mut();
    let hr = ((*vtbl).get_default_audio_endpoint)(enumerator, flow, eMultimedia, &mut dev);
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
            release(enumerator);
            let fmt = |items: &[(String, String)], def: &str| {
                items
                    .iter()
                    .map(|(n, id)| {
                        if id == def {
                            format!("{n}*")
                        } else {
                            n.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("||")
            };
            format!(
                "audio out={} ; in={} ; default_out_id={} ; default_in_id={}",
                if outs.is_empty() { "(none)".into() } else { fmt(&outs, &def_out) },
                if inns.is_empty() { "(none)".into() } else { fmt(&inns, &def_in) },
                def_out,
                def_in
            )
        },
        Err(e) => format!("audio: com_unavailable ({e})"),
    }
}

fn set_default_by_name(flow: EDataFlow, name: &str) -> Result<(), DomainError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(DomainError::ValidationFailed(
            "默认音频设备名称不能为空".into(),
        ));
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

        let mut policy: *mut core::ffi::c_void = ptr::null_mut();
        let hr = CoCreateInstance(
            &CLSID_POLICY_CONFIG,
            ptr::null_mut(),
            CLSCTX_ALL,
            &IID_IPOLICY_CONFIG,
            &mut policy,
        );
        if hr != S_OK || policy.is_null() {
            release(enumerator);
            return Err(DomainError::ProviderError(format!(
                "CoCreateInstance(IPolicyConfig) 失败 HRESULT=0x{hr:08X}"
            )));
        }
        let pvtbl = *(policy as *const *const IPolicyConfigVtbl);
        let id_w: Vec<u16> = name_to_wide(&device_id);
        // Set for console + multimedia roles so Win11 "default" matches UI expectation.
        for role in [eConsole, eMultimedia] {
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
