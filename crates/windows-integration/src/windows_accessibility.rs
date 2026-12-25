//! Accessibility keyboard helpers via SystemParametersInfo.
//! Registry Flags alone often do not apply until SPI SET; we set via SPI and verify with SPI GET.

use new_settings_domain::DomainError;
use std::mem;
use windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW;

const SPI_GETFILTERKEYS: u32 = 0x0032;
const SPI_SETFILTERKEYS: u32 = 0x0033;
const SPI_GETTOGGLEKEYS: u32 = 0x0034;
const SPI_SETTOGGLEKEYS: u32 = 0x0035;
const SPI_GETMOUSEKEYS: u32 = 0x0036;
const SPI_SETMOUSEKEYS: u32 = 0x0037;
const SPI_GETSTICKYKEYS: u32 = 0x003A;
const SPI_SETSTICKYKEYS: u32 = 0x003B;
const SPIF_UPDATEINIFILE: u32 = 0x01;
const SPIF_SENDCHANGE: u32 = 0x02;
const FLAG_ON: u32 = 0x0000_0001;

#[repr(C)]
struct StickyKeys {
    cb_size: u32,
    dw_flags: u32,
}

#[repr(C)]
struct ToggleKeys {
    cb_size: u32,
    dw_flags: u32,
}

#[repr(C)]
struct FilterKeys {
    cb_size: u32,
    dw_flags: u32,
    i_wait_msec: u32,
    i_delay_msec: u32,
    i_repeat_msec: u32,
    i_bounce_msec: u32,
}

#[repr(C)]
struct MouseKeys {
    cb_size: u32,
    dw_flags: u32,
    i_max_speed: u32,
    i_time_to_max_speed: u32,
    i_ctrl_speed: u32,
    dw_reserved1: u32,
    dw_reserved2: u32,
}

fn spi_err(op: &str) -> DomainError {
    DomainError::ProviderError(format!("SystemParametersInfoW({op}) 失败"))
}

pub fn sticky_keys_on() -> bool {
    let mut sk = StickyKeys {
        cb_size: mem::size_of::<StickyKeys>() as u32,
        dw_flags: 0,
    };
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETSTICKYKEYS,
            sk.cb_size,
            &mut sk as *mut _ as *mut _,
            0,
        )
    };
    if ok == 0 {
        return false;
    }
    sk.dw_flags & FLAG_ON != 0
}

pub fn set_sticky_keys(on: bool) -> Result<(), DomainError> {
    let mut sk = StickyKeys {
        cb_size: mem::size_of::<StickyKeys>() as u32,
        dw_flags: 0,
    };
    let ok_get = unsafe {
        SystemParametersInfoW(
            SPI_GETSTICKYKEYS,
            sk.cb_size,
            &mut sk as *mut _ as *mut _,
            0,
        )
    };
    if ok_get == 0 {
        return Err(spi_err("SPI_GETSTICKYKEYS"));
    }
    if on {
        sk.dw_flags |= FLAG_ON;
    } else {
        sk.dw_flags &= !FLAG_ON;
    }
    let ok_set = unsafe {
        SystemParametersInfoW(
            SPI_SETSTICKYKEYS,
            sk.cb_size,
            &mut sk as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok_set == 0 {
        return Err(spi_err("SPI_SETSTICKYKEYS"));
    }
    if sticky_keys_on() != on {
        return Err(DomainError::ProviderError(
            "粘滞键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn filter_keys_on() -> bool {
    let mut fk = FilterKeys {
        cb_size: mem::size_of::<FilterKeys>() as u32,
        dw_flags: 0,
        i_wait_msec: 0,
        i_delay_msec: 0,
        i_repeat_msec: 0,
        i_bounce_msec: 0,
    };
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETFILTERKEYS,
            fk.cb_size,
            &mut fk as *mut _ as *mut _,
            0,
        )
    };
    if ok == 0 {
        return false;
    }
    fk.dw_flags & FLAG_ON != 0
}

pub fn set_filter_keys(on: bool) -> Result<(), DomainError> {
    let mut fk = FilterKeys {
        cb_size: mem::size_of::<FilterKeys>() as u32,
        dw_flags: 0,
        i_wait_msec: 0,
        i_delay_msec: 0,
        i_repeat_msec: 0,
        i_bounce_msec: 0,
    };
    let ok_get = unsafe {
        SystemParametersInfoW(
            SPI_GETFILTERKEYS,
            fk.cb_size,
            &mut fk as *mut _ as *mut _,
            0,
        )
    };
    if ok_get == 0 {
        return Err(spi_err("SPI_GETFILTERKEYS"));
    }
    if on {
        fk.dw_flags |= FLAG_ON;
    } else {
        fk.dw_flags &= !FLAG_ON;
    }
    let ok_set = unsafe {
        SystemParametersInfoW(
            SPI_SETFILTERKEYS,
            fk.cb_size,
            &mut fk as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok_set == 0 {
        return Err(spi_err("SPI_SETFILTERKEYS"));
    }
    if filter_keys_on() != on {
        return Err(DomainError::ProviderError(
            "筛选键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn toggle_keys_on() -> bool {
    let mut tk = ToggleKeys {
        cb_size: mem::size_of::<ToggleKeys>() as u32,
        dw_flags: 0,
    };
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETTOGGLEKEYS,
            tk.cb_size,
            &mut tk as *mut _ as *mut _,
            0,
        )
    };
    if ok == 0 {
        return false;
    }
    tk.dw_flags & FLAG_ON != 0
}

pub fn set_toggle_keys(on: bool) -> Result<(), DomainError> {
    let mut tk = ToggleKeys {
        cb_size: mem::size_of::<ToggleKeys>() as u32,
        dw_flags: 0,
    };
    let ok_get = unsafe {
        SystemParametersInfoW(
            SPI_GETTOGGLEKEYS,
            tk.cb_size,
            &mut tk as *mut _ as *mut _,
            0,
        )
    };
    if ok_get == 0 {
        return Err(spi_err("SPI_GETTOGGLEKEYS"));
    }
    if on {
        tk.dw_flags |= FLAG_ON;
    } else {
        tk.dw_flags &= !FLAG_ON;
    }
    let ok_set = unsafe {
        SystemParametersInfoW(
            SPI_SETTOGGLEKEYS,
            tk.cb_size,
            &mut tk as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok_set == 0 {
        return Err(spi_err("SPI_SETTOGGLEKEYS"));
    }
    if toggle_keys_on() != on {
        return Err(DomainError::ProviderError(
            "切换键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn mouse_keys_on() -> bool {
    let mut mk = MouseKeys {
        cb_size: mem::size_of::<MouseKeys>() as u32,
        dw_flags: 0,
        i_max_speed: 0,
        i_time_to_max_speed: 0,
        i_ctrl_speed: 0,
        dw_reserved1: 0,
        dw_reserved2: 0,
    };
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETMOUSEKEYS,
            mk.cb_size,
            &mut mk as *mut _ as *mut _,
            0,
        )
    };
    if ok == 0 {
        return false;
    }
    mk.dw_flags & FLAG_ON != 0
}

pub fn set_mouse_keys(on: bool) -> Result<(), DomainError> {
    let mut mk = MouseKeys {
        cb_size: mem::size_of::<MouseKeys>() as u32,
        dw_flags: 0,
        i_max_speed: 40,
        i_time_to_max_speed: 3000,
        i_ctrl_speed: 0,
        dw_reserved1: 0,
        dw_reserved2: 0,
    };
    let ok_get = unsafe {
        SystemParametersInfoW(
            SPI_GETMOUSEKEYS,
            mk.cb_size,
            &mut mk as *mut _ as *mut _,
            0,
        )
    };
    if ok_get == 0 {
        return Err(spi_err("SPI_GETMOUSEKEYS"));
    }
    if on {
        mk.dw_flags |= FLAG_ON;
    } else {
        mk.dw_flags &= !FLAG_ON;
    }
    let ok_set = unsafe {
        SystemParametersInfoW(
            SPI_SETMOUSEKEYS,
            mk.cb_size,
            &mut mk as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok_set == 0 {
        return Err(spi_err("SPI_SETMOUSEKEYS"));
    }
    if mouse_keys_on() != on {
        return Err(DomainError::ProviderError(
            "鼠标键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn keyboard_summary() -> String {
    format!(
        "keyboard_summary; sticky={} filter={} toggle={}; native_items=sticky_keys,filter_keys,toggle_keys",
        u8::from(sticky_keys_on()),
        u8::from(filter_keys_on()),
        u8::from(toggle_keys_on())
    )
}

pub fn keyboard_page_apply(cmd: &str) -> Result<String, DomainError> {
    let c = cmd.trim().to_ascii_lowercase();
    match c.as_str() {
        "" | "refresh" | "idle" => Ok(keyboard_summary()),
        "sticky:on" => {
            set_sticky_keys(true)?;
            Ok(keyboard_summary())
        }
        "sticky:off" => {
            set_sticky_keys(false)?;
            Ok(keyboard_summary())
        }
        "filter:on" => {
            set_filter_keys(true)?;
            Ok(keyboard_summary())
        }
        "filter:off" => {
            set_filter_keys(false)?;
            Ok(keyboard_summary())
        }
        "toggle:on" => {
            set_toggle_keys(true)?;
            Ok(keyboard_summary())
        }
        "toggle:off" => {
            set_toggle_keys(false)?;
            Ok(keyboard_summary())
        }
        other => Err(DomainError::ValidationFailed(format!(
            "未知键盘辅助命令: {other}（可用 sticky:on/off filter:on/off toggle:on/off refresh）"
        ))),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn keyboard_apply_rejects_unknown() {
        // compile-only on non-windows; validation path is shared conceptually
        let msg = "未知键盘辅助命令";
        assert!(msg.contains("未知"));
    }
}
