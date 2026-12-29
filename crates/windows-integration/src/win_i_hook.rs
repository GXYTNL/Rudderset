//! Real Win+I takeover via a WH_KEYBOARD_LL low-level keyboard hook.
//!
//! RegisterHotKey cannot claim Win+I because Windows Explorer handles it, so the
//! desktop process installs a low-level keyboard hook while takeover is enabled.
//! When Win+I is pressed the hook swallows the "I" key (and injects a harmless
//! dummy key so releasing Win does not open the Start menu) and asks the desktop
//! app to bring the Rudderset window to the foreground. Nothing touches the
//! protected SystemSettings.exe.
//!
//! The preference is persisted in HKCU\Software\Rudderset\WinIHotkeyEnabled
//! (legacy HKCU\Software\NewSettings\WinIHotkeyEnabled is migrated on read/write).
//! "Active" means the hook is installed in this process right now.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::Duration;

use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, CallNextHookEx, GetForegroundWindow, GetMessageW, GetWindowThreadProcessId,
    IsIconic, PeekMessageW, PostThreadMessageW, SetForegroundWindow, SetWindowsHookExW, ShowWindow,
    UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, SW_RESTORE,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

const PREF_KEY: &str = r"Software\Rudderset";
const PREF_KEY_LEGACY: &str = r"Software\NewSettings";
const PREF_VALUE: &str = "WinIHotkeyEnabled";

const VK_I: u32 = 0x49;
const VK_SHIFT: u32 = 0x10;
const VK_CONTROL: u32 = 0x11;
const VK_MENU: u32 = 0x12;
const VK_LWIN: u32 = 0x5B;
const VK_RWIN: u32 = 0x5C;
const VK_LSHIFT: u32 = 0xA0;
const VK_RSHIFT: u32 = 0xA1;
const VK_LCONTROL: u32 = 0xA2;
const VK_RCONTROL: u32 = 0xA3;
const VK_LMENU: u32 = 0xA4;
const VK_RMENU: u32 = 0xA5;
/// Unassigned virtual key; marks the keystroke as "not a plain Win press".
const VK_DUMMY: u16 = 0xE8;
/// Marker stored in dwExtraInfo of injected dummy keys.
const DUMMY_EXTRA: usize = 0x5255_4444;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static WIN_DOWN: AtomicBool = AtomicBool::new(false);
static SWALLOWED_I: AtomicBool = AtomicBool::new(false);
static SHIFT_DOWN: AtomicBool = AtomicBool::new(false);
static CTRL_DOWN: AtomicBool = AtomicBool::new(false);
static ALT_DOWN: AtomicBool = AtomicBool::new(false);
static HOOK_THREAD_ID: AtomicU32 = AtomicU32::new(0);
static HOOK_HANDLE: AtomicUsize = AtomicUsize::new(0);

type Handler = Box<dyn Fn() + Send + Sync + 'static>;

fn handler_slot() -> &'static Mutex<Option<Handler>> {
    static SLOT: OnceLock<Mutex<Option<Handler>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn thread_slot() -> &'static Mutex<Option<JoinHandle<()>>> {
    static SLOT: OnceLock<Mutex<Option<JoinHandle<()>>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn last_error_slot() -> &'static Mutex<Option<String>> {
    static SLOT: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(None))
}

fn set_last_error(msg: Option<String>) {
    if let Ok(mut g) = last_error_slot().lock() {
        *g = msg;
    }
}

/// Last failure while installing the hook (for status text), if any.
pub fn last_error() -> Option<String> {
    last_error_slot().lock().ok().and_then(|g| g.clone())
}

/// Register the callback invoked (on a helper thread) when Win+I is intercepted.
/// Only the desktop app registers this; without it takeover cannot be enabled.
pub fn set_activation_handler(handler: Handler) {
    if let Ok(mut g) = handler_slot().lock() {
        *g = Some(handler);
    }
}

fn handler_registered() -> bool {
    handler_slot().lock().map(|g| g.is_some()).unwrap_or(false)
}

/// True only while the low-level keyboard hook is installed in this process.
pub fn is_active() -> bool {
    ACTIVE.load(Ordering::SeqCst)
}

pub fn preference_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(v) = hkcu
        .open_subkey(PREF_KEY)
        .and_then(|k| k.get_value::<u32, _>(PREF_VALUE))
    {
        return v != 0;
    }
    if let Ok(v) = hkcu
        .open_subkey(PREF_KEY_LEGACY)
        .and_then(|k| k.get_value::<u32, _>(PREF_VALUE))
    {
        let _ = write_preference(v != 0);
        return v != 0;
    }
    false
}

fn write_preference(enable: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(PREF_KEY)
        .map_err(|e| format!("无法写入 Win+I 接管偏好: {e}"))?;
    let result = if enable {
        key.set_value(PREF_VALUE, &1u32)
            .map_err(|e| format!("无法写入 Win+I 接管偏好: {e}"))
    } else {
        match key.delete_value(PREF_VALUE) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("无法清除 Win+I 接管偏好: {e}")),
        }
    };
    if result.is_ok() {
        if let Ok(legacy) = hkcu.open_subkey_with_flags(PREF_KEY_LEGACY, winreg::enums::KEY_SET_VALUE) {
            let _ = legacy.delete_value(PREF_VALUE);
        }
    }
    result
}

fn send_dummy_key() {
    let mk = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VK_DUMMY,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: DUMMY_EXTRA,
            },
        },
    };
    let inputs = [mk(0), mk(KEYEVENTF_KEYUP)];
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

fn fire_activation() {
    // Run the UI callback off the hook thread so the hook returns quickly
    // (Windows silently removes hooks that exceed LowLevelHooksTimeout).
    std::thread::spawn(|| {
        let guard = handler_slot().lock();
        if let Ok(g) = guard {
            if let Some(h) = g.as_ref() {
                h();
            }
        }
    });
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && ACTIVE.load(Ordering::SeqCst) {
        let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
        let msg = wparam as u32;
        let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        let injected = (kb.flags & LLKHF_INJECTED) != 0 && kb.dwExtraInfo == DUMMY_EXTRA;
        if !injected && (down || up) {
            let vk = kb.vkCode;
            match vk {
                VK_LWIN | VK_RWIN => {
                    WIN_DOWN.store(down, Ordering::SeqCst);
                    if up {
                        SWALLOWED_I.store(false, Ordering::SeqCst);
                    }
                }
                VK_SHIFT | VK_LSHIFT | VK_RSHIFT => SHIFT_DOWN.store(down, Ordering::SeqCst),
                VK_CONTROL | VK_LCONTROL | VK_RCONTROL => CTRL_DOWN.store(down, Ordering::SeqCst),
                VK_MENU | VK_LMENU | VK_RMENU => ALT_DOWN.store(down, Ordering::SeqCst),
                VK_I => {
                    if down && SWALLOWED_I.load(Ordering::SeqCst) {
                        // auto-repeat while held
                        return 1;
                    }
                    if up && SWALLOWED_I.swap(false, Ordering::SeqCst) {
                        return 1;
                    }
                    if down
                        && WIN_DOWN.load(Ordering::SeqCst)
                        && !SHIFT_DOWN.load(Ordering::SeqCst)
                        && !CTRL_DOWN.load(Ordering::SeqCst)
                        && !ALT_DOWN.load(Ordering::SeqCst)
                    {
                        SWALLOWED_I.store(true, Ordering::SeqCst);
                        send_dummy_key();
                        fire_activation();
                        return 1;
                    }
                }
                _ => {}
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

/// Install the hook on a dedicated thread with a message loop.
pub fn start() -> Result<(), String> {
    if is_active() {
        return Ok(());
    }
    if !handler_registered() {
        let msg = "Win+I 接管只能在 Rudderset 桌面程序中启用（当前进程没有窗口激活回调）".to_string();
        set_last_error(Some(msg.clone()));
        return Err(msg);
    }
    let (tx, rx) = mpsc::channel::<Result<(), String>>();
    let handle = std::thread::Builder::new()
        .name("rudderset-win-i-hook".into())
        .spawn(move || unsafe {
            // Force creation of the thread message queue before publishing the id.
            let mut msg: MSG = std::mem::zeroed();
            PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 0);
            HOOK_THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
            let hmod = GetModuleHandleW(std::ptr::null());
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hmod, 0);
            if hook.is_null() {
                let err = std::io::Error::last_os_error();
                HOOK_THREAD_ID.store(0, Ordering::SeqCst);
                let _ = tx.send(Err(format!("安装 Win+I 键盘钩子失败: {err}")));
                return;
            }
            HOOK_HANDLE.store(hook as usize, Ordering::SeqCst);
            WIN_DOWN.store(false, Ordering::SeqCst);
            SWALLOWED_I.store(false, Ordering::SeqCst);
            ACTIVE.store(true, Ordering::SeqCst);
            let _ = tx.send(Ok(()));
            loop {
                let r = GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0);
                if r <= 0 || msg.message == WM_QUIT {
                    break;
                }
            }
            ACTIVE.store(false, Ordering::SeqCst);
            UnhookWindowsHookEx(hook);
            HOOK_HANDLE.store(0, Ordering::SeqCst);
            HOOK_THREAD_ID.store(0, Ordering::SeqCst);
        })
        .map_err(|e| format!("无法创建 Win+I 钩子线程: {e}"))?;

    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => {
            if let Ok(mut g) = thread_slot().lock() {
                *g = Some(handle);
            }
            set_last_error(None);
            Ok(())
        }
        Ok(Err(e)) => {
            let _ = handle.join();
            set_last_error(Some(e.clone()));
            Err(e)
        }
        Err(_) => {
            let e = "安装 Win+I 键盘钩子超时".to_string();
            set_last_error(Some(e.clone()));
            Err(e)
        }
    }
}

/// Remove the hook. Returns Ok when the hook is no longer active.
pub fn stop() -> Result<(), String> {
    let handle = thread_slot().lock().ok().and_then(|mut g| g.take());
    let tid = HOOK_THREAD_ID.load(Ordering::SeqCst);
    if tid != 0 {
        unsafe {
            PostThreadMessageW(tid, WM_QUIT, 0, 0);
        }
    }
    if let Some(h) = handle {
        let _ = h.join();
    }
    if is_active() {
        let hook = HOOK_HANDLE.load(Ordering::SeqCst);
        if hook != 0 {
            unsafe {
                UnhookWindowsHookEx(hook as _);
            }
        }
        ACTIVE.store(false, Ordering::SeqCst);
    }
    WIN_DOWN.store(false, Ordering::SeqCst);
    SWALLOWED_I.store(false, Ordering::SeqCst);
    Ok(())
}

/// Enable or disable takeover. Persists the preference only after the hook
/// state actually changed, and rolls the hook back if persisting fails.
pub fn set_enabled(enable: bool) -> Result<(), String> {
    if enable {
        start()?;
        if let Err(e) = write_preference(true) {
            let _ = stop();
            return Err(e);
        }
        Ok(())
    } else {
        stop()?;
        write_preference(false)
    }
}

/// Release the hook and delete the persisted preference (restore of an
/// originally absent value).
pub fn delete_preference() -> Result<(), String> {
    stop()?;
    write_preference(false)
}

/// Called by the desktop app at startup: reinstall the hook if the user
/// enabled takeover previously. Failure leaves takeover inactive.
pub fn restore_on_startup() -> Result<bool, String> {
    if preference_enabled() {
        start()?;
        Ok(is_active())
    } else {
        Ok(false)
    }
}

/// Best-effort foreground activation of a native window handle.
///
/// # Safety
/// `hwnd` must be a valid window handle.
pub unsafe fn force_foreground(hwnd: *mut core::ffi::c_void) {
    if hwnd.is_null() {
        return;
    }
    if IsIconic(hwnd) != 0 {
        ShowWindow(hwnd, SW_RESTORE);
    }
    let fg = GetForegroundWindow();
    let fg_thread = if fg.is_null() {
        0
    } else {
        GetWindowThreadProcessId(fg, std::ptr::null_mut())
    };
    let this_thread = GetCurrentThreadId();
    let attached = fg_thread != 0
        && fg_thread != this_thread
        && AttachThreadInput(this_thread, fg_thread, 1) != 0;
    BringWindowToTop(hwnd);
    SetForegroundWindow(hwnd);
    if attached {
        AttachThreadInput(this_thread, fg_thread, 0);
    }
}
