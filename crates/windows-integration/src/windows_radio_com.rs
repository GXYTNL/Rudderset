//! Airplane mode via undocumented Radio Management COM (IRadioManager).
//! CLSID/IID reverse-engineered; we verify with GetSystemRadioState + registry.

use new_settings_domain::DomainError;
use std::ptr;
use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::S_OK;
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};

/// CLSID_RadioManagementAPI
const CLSID_RADIO_MANAGEMENT_API: GUID =
    GUID::from_u128(0x581333f6_28db_41be_bc7a_ff201f12f3f6);
/// IID_IRadioManager
const IID_IRADIO_MANAGER: GUID = GUID::from_u128(0xdb3afbfb_08e6_46c6_aa70_bf9a34c30ab7);

#[repr(C)]
struct IUnknownVtbl {
    query_interface: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *const GUID,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
    release: unsafe extern "system" fn(*mut core::ffi::c_void) -> u32,
}

/// Undocumented IRadioManager vtable (after IUnknown).
#[repr(C)]
struct IRadioManagerVtbl {
    base: IUnknownVtbl,
    is_rm_supported: unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> HRESULT,
    get_ui_radio_instances: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> HRESULT,
    get_system_radio_state: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut i32,
        *mut i32,
        *mut u32,
    ) -> HRESULT,
    set_system_radio_state: unsafe extern "system" fn(*mut core::ffi::c_void, i32) -> HRESULT,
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

unsafe fn release(obj: *mut core::ffi::c_void) {
    if !obj.is_null() {
        let vtbl = *(obj as *const *const IUnknownVtbl);
        ((*vtbl).release)(obj);
    }
}

/// Returns true when system radios are enabled (airplane mode OFF).
pub fn get_radios_enabled() -> Result<bool, DomainError> {
    let _com = init_com()?;
    unsafe {
        let mut mgr: *mut core::ffi::c_void = ptr::null_mut();
        let hr = CoCreateInstance(
            &CLSID_RADIO_MANAGEMENT_API,
            ptr::null_mut(),
            CLSCTX_ALL,
            &IID_IRADIO_MANAGER,
            &mut mgr,
        );
        if hr != S_OK || mgr.is_null() {
            return Err(DomainError::ProviderError(format!(
                "CoCreateInstance(IRadioManager) 失败 HRESULT=0x{hr:08X}"
            )));
        }
        let vtbl = *(mgr as *const *const IRadioManagerVtbl);
        let mut enabled: i32 = 0;
        let mut unused: i32 = 0;
        let mut reason: u32 = 0;
        let hr = ((*vtbl).get_system_radio_state)(mgr, &mut enabled, &mut unused, &mut reason);
        release(mgr);
        if hr != S_OK {
            return Err(DomainError::ProviderError(format!(
                "IRadioManager::GetSystemRadioState 失败 HRESULT=0x{hr:08X}"
            )));
        }
        Ok(enabled != 0)
    }
}

/// Set whether system radios are enabled. Airplane mode ON => radios disabled.
pub fn set_radios_enabled(enabled: bool) -> Result<(), DomainError> {
    let _com = init_com()?;
    unsafe {
        let mut mgr: *mut core::ffi::c_void = ptr::null_mut();
        let hr = CoCreateInstance(
            &CLSID_RADIO_MANAGEMENT_API,
            ptr::null_mut(),
            CLSCTX_ALL,
            &IID_IRADIO_MANAGER,
            &mut mgr,
        );
        if hr != S_OK || mgr.is_null() {
            return Err(DomainError::ProviderError(format!(
                "CoCreateInstance(IRadioManager) 失败 HRESULT=0x{hr:08X}"
            )));
        }
        let vtbl = *(mgr as *const *const IRadioManagerVtbl);
        let hr = ((*vtbl).set_system_radio_state)(mgr, i32::from(enabled));
        release(mgr);
        if hr != S_OK {
            return Err(DomainError::ProviderError(format!(
                "IRadioManager::SetSystemRadioState 失败 HRESULT=0x{hr:08X}"
            )));
        }
    }
    Ok(())
}
