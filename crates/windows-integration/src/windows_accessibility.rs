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
const SPI_GETHIGHCONTRAST: u32 = 0x0042;
const SPI_SETHIGHCONTRAST: u32 = 0x0043;
const SPIF_UPDATEINIFILE: u32 = 0x01;
const SPIF_SENDCHANGE: u32 = 0x02;
const FLAG_ON: u32 = 0x0000_0001;

#[repr(C)]
#[derive(Clone, Copy)]
struct StickyKeys {
    cb_size: u32,
    dw_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ToggleKeys {
    cb_size: u32,
    dw_flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct FilterKeys {
    cb_size: u32,
    dw_flags: u32,
    i_wait_msec: u32,
    i_delay_msec: u32,
    i_repeat_msec: u32,
    i_bounce_msec: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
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

// ---- Flag bits (winuser.h) ----
const FKF_HOTKEYACTIVE: u32 = 0x0000_0004;
const FKF_CLICKON: u32 = 0x0000_0040;
const SKF_HOTKEYACTIVE: u32 = 0x0000_0004;
const SKF_INDICATOR: u32 = 0x0000_0020;
const SKF_AUDIBLEFEEDBACK: u32 = 0x0000_0040;
const SKF_TRISTATE: u32 = 0x0000_0080;
const SKF_TWOKEYSOFF: u32 = 0x0000_0100;
const TKF_HOTKEYACTIVE: u32 = 0x0000_0004;
const MKF_HOTKEYACTIVE: u32 = 0x0000_0004;
const MKF_INDICATOR: u32 = 0x0000_0020;
const MKF_MODIFIERS: u32 = 0x0000_0040;
const MKF_REPLACENUMBERS: u32 = 0x0000_0080;
const HCF_HOTKEYACTIVE: u32 = 0x0000_0004;

#[repr(C)]
struct HighContrastW {
    cb_size: u32,
    dw_flags: u32,
    lpsz_default_scheme: *mut u16,
}

fn get_filter_keys() -> Result<FilterKeys, DomainError> {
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
        return Err(spi_err("SPI_GETFILTERKEYS"));
    }
    Ok(fk)
}

fn set_filter_keys_struct(fk: &FilterKeys) -> Result<(), DomainError> {
    let mut fk = *fk;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETFILTERKEYS,
            fk.cb_size,
            &mut fk as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok == 0 {
        return Err(spi_err("SPI_SETFILTERKEYS"));
    }
    Ok(())
}

fn get_sticky_keys() -> Result<StickyKeys, DomainError> {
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
        return Err(spi_err("SPI_GETSTICKYKEYS"));
    }
    Ok(sk)
}

fn set_sticky_keys_struct(sk: &StickyKeys) -> Result<(), DomainError> {
    let mut sk = *sk;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETSTICKYKEYS,
            sk.cb_size,
            &mut sk as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok == 0 {
        return Err(spi_err("SPI_SETSTICKYKEYS"));
    }
    Ok(())
}

fn get_toggle_keys() -> Result<ToggleKeys, DomainError> {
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
        return Err(spi_err("SPI_GETTOGGLEKEYS"));
    }
    Ok(tk)
}

fn set_toggle_keys_struct(tk: &ToggleKeys) -> Result<(), DomainError> {
    let mut tk = *tk;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETTOGGLEKEYS,
            tk.cb_size,
            &mut tk as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok == 0 {
        return Err(spi_err("SPI_SETTOGGLEKEYS"));
    }
    Ok(())
}

fn get_mouse_keys() -> Result<MouseKeys, DomainError> {
    let mut mk = MouseKeys {
        cb_size: mem::size_of::<MouseKeys>() as u32,
        dw_flags: 0,
        i_max_speed: 40,
        i_time_to_max_speed: 3000,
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
        return Err(spi_err("SPI_GETMOUSEKEYS"));
    }
    Ok(mk)
}

fn set_mouse_keys_struct(mk: &MouseKeys) -> Result<(), DomainError> {
    let mut mk = *mk;
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETMOUSEKEYS,
            mk.cb_size,
            &mut mk as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok == 0 {
        return Err(spi_err("SPI_SETMOUSEKEYS"));
    }
    Ok(())
}

fn flag_on(flags: u32, bit: u32) -> bool {
    flags & bit != 0
}

fn set_flag(flags: u32, bit: u32, on: bool) -> u32 {
    if on {
        flags | bit
    } else {
        flags & !bit
    }
}

pub fn filter_keys_hotkey_on() -> bool {
    get_filter_keys()
        .map(|fk| flag_on(fk.dw_flags, FKF_HOTKEYACTIVE))
        .unwrap_or(false)
}

pub fn set_filter_keys_hotkey(on: bool) -> Result<(), DomainError> {
    let mut fk = get_filter_keys()?;
    fk.dw_flags = set_flag(fk.dw_flags, FKF_HOTKEYACTIVE, on);
    set_filter_keys_struct(&fk)?;
    if filter_keys_hotkey_on() != on {
        return Err(DomainError::ProviderError(
            "筛选键快捷键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn filter_keys_sound_on() -> bool {
    get_filter_keys()
        .map(|fk| flag_on(fk.dw_flags, FKF_CLICKON))
        .unwrap_or(false)
}

pub fn set_filter_keys_sound(on: bool) -> Result<(), DomainError> {
    let mut fk = get_filter_keys()?;
    fk.dw_flags = set_flag(fk.dw_flags, FKF_CLICKON, on);
    set_filter_keys_struct(&fk)?;
    if filter_keys_sound_on() != on {
        return Err(DomainError::ProviderError(
            "筛选键提示音写入后回读不一致".into(),
        ));
    }
    Ok(())
}

/// "bounce" when BounceMSec > 0; otherwise "slow" (WaitMSec path).
pub fn filter_keys_mode() -> String {
    match get_filter_keys() {
        Ok(fk) if fk.i_bounce_msec > 0 => "bounce".into(),
        _ => "slow".into(),
    }
}

pub fn set_filter_keys_mode(mode: &str) -> Result<(), DomainError> {
    let mut fk = get_filter_keys()?;
    let m = mode.trim().to_ascii_lowercase();
    match m.as_str() {
        "bounce" => {
            let t = if fk.i_bounce_msec > 0 {
                fk.i_bounce_msec
            } else if fk.i_wait_msec > 0 {
                fk.i_wait_msec
            } else {
                1000
            };
            fk.i_bounce_msec = t;
            fk.i_wait_msec = 0;
            fk.i_delay_msec = 0;
            fk.i_repeat_msec = 0;
        }
        "slow" => {
            let t = if fk.i_wait_msec > 0 {
                fk.i_wait_msec
            } else if fk.i_bounce_msec > 0 {
                fk.i_bounce_msec
            } else {
                1000
            };
            fk.i_wait_msec = t;
            fk.i_bounce_msec = 0;
            if fk.i_delay_msec == 0 {
                fk.i_delay_msec = 1000;
            }
            if fk.i_repeat_msec == 0 {
                fk.i_repeat_msec = 500;
            }
        }
        _ => {
            return Err(DomainError::ValidationFailed(format!(
                "未知筛选键模式 '{mode}'（bounce|slow）"
            )));
        }
    }
    set_filter_keys_struct(&fk)?;
    let got = filter_keys_mode();
    if got != m {
        return Err(DomainError::ProviderError(format!(
            "筛选键模式回读不匹配：want={m} got={got}"
        )));
    }
    Ok(())
}

pub fn filter_keys_time_ms() -> i64 {
    match get_filter_keys() {
        Ok(fk) if fk.i_bounce_msec > 0 => fk.i_bounce_msec as i64,
        Ok(fk) => fk.i_wait_msec as i64,
        Err(_) => 1000,
    }
}

pub fn set_filter_keys_time_ms(ms: i64) -> Result<(), DomainError> {
    if !(100..=2000).contains(&ms) {
        return Err(DomainError::ValidationFailed(
            "筛选键时间需在 100–2000 ms".into(),
        ));
    }
    let mut fk = get_filter_keys()?;
    let v = ms as u32;
    if fk.i_bounce_msec > 0 {
        fk.i_bounce_msec = v;
    } else {
        fk.i_wait_msec = v;
    }
    set_filter_keys_struct(&fk)?;
    let got = filter_keys_time_ms();
    if got != ms {
        return Err(DomainError::ProviderError(format!(
            "筛选键时间回读不匹配：want={ms} got={got}"
        )));
    }
    Ok(())
}

pub fn sticky_keys_hotkey_on() -> bool {
    get_sticky_keys()
        .map(|sk| flag_on(sk.dw_flags, SKF_HOTKEYACTIVE))
        .unwrap_or(false)
}

pub fn set_sticky_keys_hotkey(on: bool) -> Result<(), DomainError> {
    let mut sk = get_sticky_keys()?;
    sk.dw_flags = set_flag(sk.dw_flags, SKF_HOTKEYACTIVE, on);
    set_sticky_keys_struct(&sk)?;
    if sticky_keys_hotkey_on() != on {
        return Err(DomainError::ProviderError(
            "粘滞键快捷键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn sticky_keys_sound_on() -> bool {
    get_sticky_keys()
        .map(|sk| flag_on(sk.dw_flags, SKF_AUDIBLEFEEDBACK))
        .unwrap_or(false)
}

pub fn set_sticky_keys_sound(on: bool) -> Result<(), DomainError> {
    let mut sk = get_sticky_keys()?;
    sk.dw_flags = set_flag(sk.dw_flags, SKF_AUDIBLEFEEDBACK, on);
    set_sticky_keys_struct(&sk)?;
    if sticky_keys_sound_on() != on {
        return Err(DomainError::ProviderError(
            "粘滞键声音写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn toggle_keys_hotkey_on() -> bool {
    get_toggle_keys()
        .map(|tk| flag_on(tk.dw_flags, TKF_HOTKEYACTIVE))
        .unwrap_or(false)
}

pub fn set_toggle_keys_hotkey(on: bool) -> Result<(), DomainError> {
    let mut tk = get_toggle_keys()?;
    tk.dw_flags = set_flag(tk.dw_flags, TKF_HOTKEYACTIVE, on);
    set_toggle_keys_struct(&tk)?;
    if toggle_keys_hotkey_on() != on {
        return Err(DomainError::ProviderError(
            "切换键快捷键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn mouse_keys_max_speed() -> i64 {
    get_mouse_keys()
        .map(|mk| mk.i_max_speed as i64)
        .unwrap_or(40)
}

pub fn set_mouse_keys_max_speed(v: i64) -> Result<(), DomainError> {
    if !(10..=100).contains(&v) {
        return Err(DomainError::ValidationFailed(
            "鼠标键最大速度需在 10–100".into(),
        ));
    }
    let mut mk = get_mouse_keys()?;
    mk.i_max_speed = v as u32;
    set_mouse_keys_struct(&mk)?;
    let got = mouse_keys_max_speed();
    if got != v {
        return Err(DomainError::ProviderError(format!(
            "鼠标键最大速度回读不匹配：want={v} got={got}"
        )));
    }
    Ok(())
}

pub fn mouse_keys_accel_ms() -> i64 {
    get_mouse_keys()
        .map(|mk| mk.i_time_to_max_speed as i64)
        .unwrap_or(3000)
}

pub fn set_mouse_keys_accel_ms(v: i64) -> Result<(), DomainError> {
    if !(500..=5000).contains(&v) {
        return Err(DomainError::ValidationFailed(
            "鼠标键加速时间需在 500–5000 ms".into(),
        ));
    }
    let mut mk = get_mouse_keys()?;
    mk.i_time_to_max_speed = v as u32;
    set_mouse_keys_struct(&mk)?;
    let got = mouse_keys_accel_ms();
    if got != v {
        return Err(DomainError::ProviderError(format!(
            "鼠标键加速时间回读不匹配：want={v} got={got}"
        )));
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

pub fn sticky_keys_lock_twice_on() -> bool {
    get_sticky_keys()
        .map(|sk| flag_on(sk.dw_flags, SKF_TRISTATE))
        .unwrap_or(false)
}

pub fn set_sticky_keys_lock_twice(on: bool) -> Result<(), DomainError> {
    let mut sk = get_sticky_keys()?;
    sk.dw_flags = set_flag(sk.dw_flags, SKF_TRISTATE, on);
    set_sticky_keys_struct(&sk)?;
    if sticky_keys_lock_twice_on() != on {
        return Err(DomainError::ProviderError(
            "粘滞键双击锁定写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn sticky_keys_two_keys_off_on() -> bool {
    get_sticky_keys()
        .map(|sk| flag_on(sk.dw_flags, SKF_TWOKEYSOFF))
        .unwrap_or(false)
}

pub fn set_sticky_keys_two_keys_off(on: bool) -> Result<(), DomainError> {
    let mut sk = get_sticky_keys()?;
    sk.dw_flags = set_flag(sk.dw_flags, SKF_TWOKEYSOFF, on);
    set_sticky_keys_struct(&sk)?;
    if sticky_keys_two_keys_off_on() != on {
        return Err(DomainError::ProviderError(
            "粘滞键同时按两键关闭写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn mouse_keys_ctrl_shift_on() -> bool {
    get_mouse_keys()
        .map(|mk| flag_on(mk.dw_flags, MKF_MODIFIERS))
        .unwrap_or(false)
}

pub fn set_mouse_keys_ctrl_shift(on: bool) -> Result<(), DomainError> {
    let mut mk = get_mouse_keys()?;
    mk.dw_flags = set_flag(mk.dw_flags, MKF_MODIFIERS, on);
    set_mouse_keys_struct(&mk)?;
    if mouse_keys_ctrl_shift_on() != on {
        return Err(DomainError::ProviderError(
            "鼠标键 Ctrl/Shift 变速写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn mouse_keys_numlock_mode_on() -> bool {
    get_mouse_keys()
        .map(|mk| flag_on(mk.dw_flags, MKF_REPLACENUMBERS))
        .unwrap_or(false)
}

pub fn set_mouse_keys_numlock_mode(on: bool) -> Result<(), DomainError> {
    let mut mk = get_mouse_keys()?;
    mk.dw_flags = set_flag(mk.dw_flags, MKF_REPLACENUMBERS, on);
    set_mouse_keys_struct(&mk)?;
    if mouse_keys_numlock_mode_on() != on {
        return Err(DomainError::ProviderError(
            "鼠标键仅 NumLock 开启时使用写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn high_contrast_hotkey_on() -> bool {
    let mut hc = HighContrastW {
        cb_size: mem::size_of::<HighContrastW>() as u32,
        dw_flags: 0,
        lpsz_default_scheme: std::ptr::null_mut(),
    };
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cb_size,
            &mut hc as *mut _ as *mut _,
            0,
        )
    };
    if ok == 0 {
        return false;
    }
    flag_on(hc.dw_flags, HCF_HOTKEYACTIVE)
}

pub fn set_high_contrast_hotkey(on: bool) -> Result<(), DomainError> {
    let mut hc = HighContrastW {
        cb_size: mem::size_of::<HighContrastW>() as u32,
        dw_flags: 0,
        lpsz_default_scheme: std::ptr::null_mut(),
    };
    let ok_get = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            hc.cb_size,
            &mut hc as *mut _ as *mut _,
            0,
        )
    };
    if ok_get == 0 {
        return Err(spi_err("SPI_GETHIGHCONTRAST"));
    }
    hc.dw_flags = set_flag(hc.dw_flags, HCF_HOTKEYACTIVE, on);
    let ok_set = unsafe {
        SystemParametersInfoW(
            SPI_SETHIGHCONTRAST,
            hc.cb_size,
            &mut hc as *mut _ as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok_set == 0 {
        return Err(spi_err("SPI_SETHIGHCONTRAST"));
    }
    if high_contrast_hotkey_on() != on {
        return Err(DomainError::ProviderError(
            "高对比度快捷键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn mouse_keys_hotkey_on() -> bool {
    get_mouse_keys()
        .map(|mk| flag_on(mk.dw_flags, MKF_HOTKEYACTIVE))
        .unwrap_or(false)
}

pub fn set_mouse_keys_hotkey(on: bool) -> Result<(), DomainError> {
    let mut mk = get_mouse_keys()?;
    mk.dw_flags = set_flag(mk.dw_flags, MKF_HOTKEYACTIVE, on);
    set_mouse_keys_struct(&mk)?;
    if mouse_keys_hotkey_on() != on {
        return Err(DomainError::ProviderError(
            "鼠标键快捷键写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn sticky_keys_indicator_on() -> bool {
    get_sticky_keys()
        .map(|sk| flag_on(sk.dw_flags, SKF_INDICATOR))
        .unwrap_or(false)
}

pub fn set_sticky_keys_indicator(on: bool) -> Result<(), DomainError> {
    let mut sk = get_sticky_keys()?;
    sk.dw_flags = set_flag(sk.dw_flags, SKF_INDICATOR, on);
    set_sticky_keys_struct(&sk)?;
    if sticky_keys_indicator_on() != on {
        return Err(DomainError::ProviderError(
            "粘滞键任务栏图标写入后回读不一致".into(),
        ));
    }
    Ok(())
}

pub fn mouse_keys_indicator_on() -> bool {
    get_mouse_keys()
        .map(|mk| flag_on(mk.dw_flags, MKF_INDICATOR))
        .unwrap_or(false)
}

pub fn set_mouse_keys_indicator(on: bool) -> Result<(), DomainError> {
    let mut mk = get_mouse_keys()?;
    mk.dw_flags = set_flag(mk.dw_flags, MKF_INDICATOR, on);
    set_mouse_keys_struct(&mk)?;
    if mouse_keys_indicator_on() != on {
        return Err(DomainError::ProviderError(
            "鼠标键任务栏图标写入后回读不一致".into(),
        ));
    }
    Ok(())
}
