//! Taskbar auto-hide and desktop icon visibility helpers (Windows only).
//!
//! Auto-hide: SHAppBarMessage(ABM_GETSTATE/SETSTATE) for live state, plus StuckRects3
//! Settings[8] bit0 for persistence across Explorer restarts. Readback via ABM_GETSTATE.
//! Desktop icons: HideDesktopIcons\\NewStartPanel (+ ClassicStartMenu mirror), 0=show 1=hide.

use new_settings_domain::DomainError;

#[cfg(windows)]
use std::mem::size_of;
#[cfg(windows)]
use windows_sys::Win32::Foundation::{LPARAM, RECT};
#[cfg(windows)]
use windows_sys::Win32::UI::Shell::{
    SHAppBarMessage, SHChangeNotify, ABM_GETSTATE, ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE,
    APPBARDATA, SHCNE_ASSOCCHANGED, SHCNF_IDLIST,
};
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;
#[cfg(windows)]
use winreg::enums::*;
#[cfg(windows)]
use winreg::RegKey;

pub const DESKTOP_ICON_THIS_PC: &str = "{20D04FE0-3AEA-1069-A2D8-08002B30309D}";
pub const DESKTOP_ICON_USER_FILES: &str = "{59031a47-3f72-44a7-89c5-5595fe6b30ee}";
pub const DESKTOP_ICON_NETWORK: &str = "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}";
pub const DESKTOP_ICON_RECYCLE_BIN: &str = "{645FF040-5081-101B-9F08-00AA002F954E}";
pub const DESKTOP_ICON_CONTROL_PANEL: &str = "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}";

const HIDE_ICONS_NEW: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel";
const HIDE_ICONS_CLASSIC: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\ClassicStartMenu";
const STUCKRECTS3: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StuckRects3";

#[cfg(windows)]
fn taskbar_hwnd() -> windows_sys::Win32::Foundation::HWND {
    unsafe {
        let mut class: Vec<u16> = "Shell_TrayWnd".encode_utf16().collect();
        class.push(0);
        FindWindowW(class.as_ptr(), std::ptr::null())
    }
}

#[cfg(windows)]
fn appbardata_for_taskbar() -> APPBARDATA {
    APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: taskbar_hwnd(),
        uCallbackMessage: 0,
        uEdge: 0,
        rc: RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        lParam: 0,
    }
}

/// Live auto-hide bit from the shell appbar API.
#[cfg(windows)]
pub fn taskbar_autohide_get() -> bool {
    unsafe {
        let mut abd = appbardata_for_taskbar();
        let state = SHAppBarMessage(ABM_GETSTATE, &mut abd) as u32;
        (state & ABS_AUTOHIDE) != 0
    }
}

#[cfg(windows)]
fn stuckrects_autohide_get() -> Option<bool> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu.open_subkey(STUCKRECTS3).ok()?;
    let v = key.get_raw_value("Settings").ok()?;
    if v.bytes.len() <= 8 {
        return None;
    }
    Some((v.bytes[8] & 0x01) != 0)
}

#[cfg(windows)]
fn stuckrects_autohide_set(on: bool) -> Result<(), DomainError> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(STUCKRECTS3, KEY_READ | KEY_WRITE)
        .map_err(|e| DomainError::ProviderError(format!("打开 StuckRects3 失败: {e}")))?;
    let current = key
        .get_raw_value("Settings")
        .map_err(|e| DomainError::ProviderError(format!("读取 StuckRects3 Settings 失败: {e}")))?;
    if current.bytes.len() <= 8 {
        return Err(DomainError::ProviderError(
            "StuckRects3 Settings 过短，无法写入自动隐藏位".into(),
        ));
    }
    let mut bytes = current.bytes.clone();
    if on {
        bytes[8] |= 0x01;
    } else {
        bytes[8] &= !0x01;
    }
    key.set_raw_value(
        "Settings",
        &winreg::RegValue {
            bytes,
            vtype: current.vtype,
        },
    )
    .map_err(|e| DomainError::ProviderError(format!("写入 StuckRects3 Settings 失败: {e}")))?;
    let again = key
        .get_raw_value("Settings")
        .map_err(|e| DomainError::ProviderError(format!("回读 StuckRects3 失败: {e}")))?;
    if again.bytes.len() <= 8 || ((again.bytes[8] & 0x01) != 0) != on {
        return Err(DomainError::ProviderError(format!(
            "StuckRects3 自动隐藏回读不匹配：want={on}"
        )));
    }
    Ok(())
}

/// Set taskbar auto-hide: persist via StuckRects3 when present, apply live via ABM_SETSTATE,
/// verify with ABM_GETSTATE. Does not restart Explorer.
#[cfg(windows)]
pub fn taskbar_autohide_apply(on: bool) -> Result<(), DomainError> {
    match stuckrects_autohide_set(on) {
        Ok(()) => {}
        Err(e) => {
            let msg = format!("{e}");
            if !msg.contains("打开 StuckRects3") && !msg.contains("读取 StuckRects3") {
                return Err(e);
            }
        }
    }

    unsafe {
        let mut abd = appbardata_for_taskbar();
        let current = SHAppBarMessage(ABM_GETSTATE, &mut abd) as u32;
        let mut next = current & ABS_ALWAYSONTOP;
        if next == 0 {
            next = ABS_ALWAYSONTOP;
        }
        if on {
            next |= ABS_AUTOHIDE;
        }
        abd.lParam = next as LPARAM;
        let _ = SHAppBarMessage(ABM_SETSTATE, &mut abd);
    }

    let got = taskbar_autohide_get();
    if got != on {
        let stuck = stuckrects_autohide_get();
        return Err(DomainError::ProviderError(format!(
            "任务栏自动隐藏回读不匹配：want={on} got_live={got} stuckrects={stuck:?}"
        )));
    }
    Ok(())
}

#[cfg(windows)]
pub fn desktop_icon_is_shown(clsid: &str) -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let default_hide: u32 = if clsid.eq_ignore_ascii_case(DESKTOP_ICON_RECYCLE_BIN) {
        0
    } else {
        1
    };
    let hide = hkcu
        .open_subkey(HIDE_ICONS_NEW)
        .ok()
        .and_then(|k| k.get_value::<u32, _>(clsid).ok())
        .unwrap_or(default_hide);
    hide == 0
}

#[cfg(windows)]
pub fn desktop_icon_set_shown(clsid: &str, show: bool) -> Result<(), DomainError> {
    let hide: u32 = if show { 0 } else { 1 };
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    for path in [HIDE_ICONS_NEW, HIDE_ICONS_CLASSIC] {
        let (key, _) = hkcu
            .create_subkey(path)
            .map_err(|e| DomainError::ProviderError(format!("创建 {path} 失败: {e}")))?;
        key.set_value(clsid, &hide)
            .map_err(|e| DomainError::ProviderError(format!("写入桌面图标 {clsid} 失败: {e}")))?;
        let got: u32 = key.get_value(clsid).unwrap_or(!hide);
        if got != hide {
            return Err(DomainError::ProviderError(format!(
                "桌面图标回读不匹配 {path} {clsid}: want_hide={hide} got={got}"
            )));
        }
    }
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
    if desktop_icon_is_shown(clsid) != show {
        return Err(DomainError::ProviderError(format!(
            "桌面图标 NewStartPanel 回读不匹配：{clsid} want_show={show}"
        )));
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn taskbar_autohide_get() -> bool {
    false
}

#[cfg(not(windows))]
pub fn taskbar_autohide_apply(_on: bool) -> Result<(), DomainError> {
    Err(DomainError::ProviderError(
        "taskbar autohide requires Windows".into(),
    ))
}

#[cfg(not(windows))]
pub fn desktop_icon_is_shown(_clsid: &str) -> bool {
    false
}

#[cfg(not(windows))]
pub fn desktop_icon_set_shown(_clsid: &str, _show: bool) -> Result<(), DomainError> {
    Err(DomainError::ProviderError(
        "desktop icons require Windows".into(),
    ))
}
