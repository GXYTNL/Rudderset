#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use new_settings_app_core::{AppCore, AppStateSnapshot};
use new_settings_domain::{
    AdvancedSnapshot, AppMode, AuditEntry, OperationHistoryEntry, OperationPlan, OperationResult,
    SettingCategory, SettingDetail, SettingValue, SnapshotDiff, SnapshotSummary, SystemOverview,
};
use new_settings_search_engine::{SearchQuery, SearchResponse};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

struct ManagedCore(Arc<AppCore>);

struct StartupDeepLink(Mutex<Option<String>>);

#[derive(Debug, Default, PartialEq, Eq)]
struct CliLaunchOptions {
    start_minimized: bool,
    deep_link: Option<String>,
}

fn parse_cli_args<I, S>(args: I) -> CliLaunchOptions
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let mut opts = CliLaunchOptions::default();
    for arg in args {
        let a = arg.as_ref().trim();
        if a.eq_ignore_ascii_case("--minimized") || a == "-m" {
            opts.start_minimized = true;
        } else if opts.deep_link.is_none()
            && a.len() >= "rudderset://".len()
            && a[.."rudderset://".len()].eq_ignore_ascii_case("rudderset://")
        {
            opts.deep_link = Some(a.to_string());
        }
    }
    opts
}

#[tauri::command]
fn get_startup_deep_link(state: State<'_, StartupDeepLink>) -> Option<String> {
    state.0.lock().ok().and_then(|mut g| g.take())
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        // Foreground-lock rules can stop set_focus from raising the window when
        // another app (e.g. right after Win+I) owns the foreground.
        #[cfg(windows)]
        if let Ok(hwnd) = window.hwnd() {
            unsafe {
                new_settings_windows_integration::win_i_hook::force_foreground(hwnd.0);
            }
        }
    }
}

/// Register the Win+I activation callback and reinstall the keyboard hook if
/// the user enabled takeover in a previous session.
fn setup_win_i_takeover(app: &AppHandle) {
    #[cfg(windows)]
    {
        let handle = app.clone();
        new_settings_windows_integration::win_i_hook::set_activation_handler(Box::new(move || {
            let inner = handle.clone();
            let _ = handle.run_on_main_thread(move || show_main_window(&inner));
        }));
        match new_settings_windows_integration::win_i_hook::restore_on_startup() {
            Ok(_) => {}
            Err(e) => eprintln!("Win+I takeover could not be restored: {e}"),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = app;
    }
}

async fn run_blocking<T, F>(core: &State<'_, ManagedCore>, f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&AppCore) -> Result<T, String> + Send + 'static,
{
    let core = Arc::clone(&core.0);
    tauri::async_runtime::spawn_blocking(move || f(&core))
        .await
        .map_err(|e| format!("后台任务执行失败: {e}"))?
}

#[tauri::command]
fn app_hide_to_tray(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn app_exit(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("仅允许打开 https:// 外部链接".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("无法打开外部链接: {e}"))?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::process::Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| format!("无法打开外部链接: {e}"))?;
        Ok(())
    }
}

#[tauri::command]
async fn get_app_state(core: State<'_, ManagedCore>) -> Result<AppStateSnapshot, String> {
    run_blocking(&core, |c| c.get_app_state().map_err(|e| e.to_string())).await
}

#[tauri::command]
async fn search_settings(
    core: State<'_, ManagedCore>,
    query: SearchQuery,
) -> Result<SearchResponse, String> {
    run_blocking(&core, move |c| {
        c.search_settings(query).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn list_settings_by_category(
    core: State<'_, ManagedCore>,
    category: Option<SettingCategory>,
) -> Result<Vec<SettingDetail>, String> {
    run_blocking(&core, move |c| {
        c.list_settings_by_category(category)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn get_setting_detail(
    core: State<'_, ManagedCore>,
    setting_id: String,
) -> Result<SettingDetail, String> {
    run_blocking(&core, move |c| {
        c.get_setting_detail(&setting_id).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn toggle_favorite(
    core: State<'_, ManagedCore>,
    setting_id: String,
) -> Result<bool, String> {
    run_blocking(&core, move |c| {
        c.toggle_favorite(&setting_id).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn set_app_mode(core: State<'_, ManagedCore>, mode: AppMode) -> Result<AppMode, String> {
    run_blocking(&core, move |c| {
        c.set_app_mode(mode).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn create_operation_plan(
    core: State<'_, ManagedCore>,
    setting_id: String,
    target_value: SettingValue,
    simulate_failure: bool,
) -> Result<OperationPlan, String> {
    run_blocking(&core, move |c| {
        c.create_operation_plan(&setting_id, target_value, simulate_failure)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn create_one_click_integration_plan(
    core: State<'_, ManagedCore>,
    enable_all: bool,
) -> Result<OperationPlan, String> {
    run_blocking(&core, move |c| {
        c.create_one_click_integration_plan(enable_all)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn confirm_and_execute_plan(
    core: State<'_, ManagedCore>,
    plan_id: String,
    user_confirmed: bool,
    double_confirm_input: Option<String>,
) -> Result<OperationResult, String> {
    run_blocking(&core, move |c| {
        c.confirm_and_execute_plan(&plan_id, user_confirmed, double_confirm_input.as_deref())
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn list_snapshots(core: State<'_, ManagedCore>) -> Result<Vec<SnapshotSummary>, String> {
    run_blocking(&core, |c| c.list_snapshots().map_err(|e| e.to_string())).await
}

#[tauri::command]
async fn create_manual_snapshot(
    core: State<'_, ManagedCore>,
    name: String,
    description: String,
) -> Result<SnapshotSummary, String> {
    run_blocking(&core, move |c| {
        c.create_manual_snapshot(name, description)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn diff_snapshot(
    core: State<'_, ManagedCore>,
    snapshot_id: String,
) -> Result<SnapshotDiff, String> {
    run_blocking(&core, move |c| {
        c.diff_snapshot(&snapshot_id).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn plan_snapshot_restore(
    core: State<'_, ManagedCore>,
    snapshot_id: String,
    selected_ids: Option<Vec<String>>,
) -> Result<OperationPlan, String> {
    run_blocking(&core, move |c| {
        c.plan_snapshot_restore(&snapshot_id, selected_ids)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn list_audit_logs(
    core: State<'_, ManagedCore>,
    limit: Option<usize>,
) -> Result<Vec<AuditEntry>, String> {
    run_blocking(&core, move |c| {
        c.list_audit_logs(limit.unwrap_or(100))
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn list_operation_history(
    core: State<'_, ManagedCore>,
    limit: Option<usize>,
) -> Result<Vec<OperationHistoryEntry>, String> {
    run_blocking(&core, move |c| {
        c.list_operation_history(limit.unwrap_or(200))
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn plan_restore_from_history(
    core: State<'_, ManagedCore>,
    history_id: String,
) -> Result<OperationPlan, String> {
    run_blocking(&core, move |c| {
        c.plan_restore_from_history(&history_id)
            .map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn get_system_overview(core: State<'_, ManagedCore>) -> Result<SystemOverview, String> {
    run_blocking(&core, |c| {
        c.get_system_overview().map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
async fn get_advanced_snapshot(core: State<'_, ManagedCore>) -> Result<AdvancedSnapshot, String> {
    run_blocking(&core, |c| Ok(c.get_advanced_snapshot())).await
}

#[tauri::command]
async fn open_settings_uri(
    core: State<'_, ManagedCore>,
    uri: String,
) -> Result<String, String> {
    run_blocking(&core, move |c| {
        c.open_settings_uri(&uri).map_err(|e| e.to_string())
    })
    .await
}

// ---- Custom integrated title bar (decorations are disabled) ----

#[tauri::command]
fn window_minimize(window: tauri::WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
fn window_toggle_maximize(window: tauri::WebviewWindow) -> Result<bool, String> {
    let maximized = window.is_maximized().map_err(|e| e.to_string())?;
    if maximized {
        window.unmaximize().map_err(|e| e.to_string())?;
    } else {
        window.maximize().map_err(|e| e.to_string())?;
    }
    window.is_maximized().map_err(|e| e.to_string())
}

#[tauri::command]
fn window_is_maximized(window: tauri::WebviewWindow) -> Result<bool, String> {
    window.is_maximized().map_err(|e| e.to_string())
}

#[tauri::command]
fn window_start_dragging(window: tauri::WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

/// Title-bar close button: same flow as the OS close request (tray / exit prompt).
#[tauri::command]
fn window_request_close(window: tauri::WebviewWindow) -> Result<(), String> {
    window
        .emit("rudderset://close-requested", ())
        .map_err(|e| e.to_string())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct WindowsThemeInfo {
    mode: String,
    accent_hex: String,
    source: String,
}

#[cfg(windows)]
fn abgr_to_hex(value: u32) -> String {
    let r = value & 0xff;
    let g = (value >> 8) & 0xff;
    let b = (value >> 16) & 0xff;
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Reads the Windows app theme (light/dark) and accent color from HKCU.
#[tauri::command]
fn get_windows_theme_info() -> WindowsThemeInfo {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let mode = hkcu
            .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
            .and_then(|k| k.get_value::<u32, _>("AppsUseLightTheme"))
            .map(|v| if v == 0 { "dark" } else { "light" })
            .unwrap_or("light");
        let accent = hkcu
            .open_subkey("Software\\Microsoft\\Windows\\DWM")
            .and_then(|k| k.get_value::<u32, _>("AccentColor"))
            .ok()
            .or_else(|| {
                hkcu.open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent")
                    .and_then(|k| k.get_value::<u32, _>("AccentColorMenu"))
                    .ok()
            });
        WindowsThemeInfo {
            mode: mode.to_string(),
            accent_hex: accent.map(abgr_to_hex).unwrap_or_else(|| "#0067c0".to_string()),
            source: "windows-registry".to_string(),
        }
    }
    #[cfg(not(windows))]
    {
        WindowsThemeInfo {
            mode: "light".to_string(),
            accent_hex: "#0067c0".to_string(),
            source: "fallback".to_string(),
        }
    }
}

/// Maintenance entry points used by Uninstall.exe. They run before Tauri starts,
/// so no window or WebView is created, and then exit.
fn handle_maintenance_args() -> bool {
    use new_settings_windows_integration::app_maintenance as m;
    match m::maintenance_mode(std::env::args().skip(1)) {
        m::MaintenanceMode::None => false,
        m::MaintenanceMode::UninstallCleanup => {
            let report = m::uninstall_cleanup(true);
            std::process::exit(if report.overlay_needs_admin { 2 } else { 0 });
        }
        m::MaintenanceMode::UninstallCleanupElevated => {
            let report = m::uninstall_cleanup_elevated();
            std::process::exit(if report.overlay_needs_admin { 2 } else { 0 });
        }
    }
}

#[tauri::command]
async fn download_app_update(url: String, expected_size: Option<u64>) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        new_settings_windows_integration::app_maintenance::download_setup(&url, expected_size)
            .map(|p| p.display().to_string())
    })
    .await
    .map_err(|e| format!("后台任务执行失败: {e}"))?
}

#[tauri::command]
fn install_app_update(app: AppHandle, path: String) -> Result<(), String> {
    new_settings_windows_integration::app_maintenance::launch_setup_after_exit(std::path::Path::new(
        &path,
    ))?;
    // Give the waiter a moment to start, then exit so the installer can replace files.
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(700));
        app.exit(0);
    });
    Ok(())
}

#[tauri::command]
fn launch_app_uninstaller() -> Result<String, String> {
    new_settings_windows_integration::app_maintenance::launch_uninstaller()
}


struct TrayMenuItems {
    show: MenuItem<tauri::Wry>,
    settings: MenuItem<tauri::Wry>,
    quit: MenuItem<tauri::Wry>,
}

fn load_tray_icon(mode: &str) -> Option<tauri::image::Image<'static>> {
    // Light taskbar/theme → dark glyph; dark theme → light glyph.
    let bytes: &'static [u8] = if mode == "light" {
        include_bytes!("../../apps/desktop/src/assets/tray-dark.png")
    } else {
        include_bytes!("../../apps/desktop/src/assets/tray-light.png")
    };
    tauri::image::Image::from_bytes(bytes).ok()
}

fn system_tray_theme_mode() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        // Prefer taskbar theme; fall back to app theme.
        let light = hkcu
            .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
            .ok()
            .and_then(|k| {
                k.get_value::<u32, _>("SystemUsesLightTheme")
                    .or_else(|_| k.get_value::<u32, _>("AppsUseLightTheme"))
                    .ok()
            })
            .unwrap_or(1);
        if light == 0 {
            "dark".into()
        } else {
            "light".into()
        }
    }
    #[cfg(not(windows))]
    {
        "dark".into()
    }
}

#[tauri::command]
fn set_tray_theme(app: AppHandle, mode: String) -> Result<(), String> {
    let theme = if mode == "light" || mode == "dark" {
        mode
    } else {
        system_tray_theme_mode()
    };
    if let Some(tray) = app.tray_by_id("rudderset-tray") {
        if let Some(icon) = load_tray_icon(&theme) {
            tray.set_icon(Some(icon)).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[tauri::command]
fn get_shell_file_icon(command: String) -> Option<String> {
    new_settings_windows_integration::shell_icon::extract_command_icon_bmp_base64(&command)
}

/// Keep the native tray menu and tooltip in the same language as the app UI.
#[tauri::command]
fn set_tray_language(app: AppHandle, language: String) -> Result<(), String> {
    let english = language == "en-US";
    let items = app.state::<TrayMenuItems>();
    let (show, settings, quit, tip) = if english {
        (
            "Show main window",
            "App settings",
            "Quit Rudderset",
            "Rudderset — Windows 11 settings enhancement",
        )
    } else {
        (
            "显示主窗口",
            "软件设置",
            "退出 Rudderset",
            "Rudderset — Windows 11 原生设置增强工具",
        )
    };
    items.show.set_text(show).map_err(|e| e.to_string())?;
    items.settings.set_text(settings).map_err(|e| e.to_string())?;
    items.quit.set_text(quit).map_err(|e| e.to_string())?;
    if let Some(tray) = app.tray_by_id("rudderset-tray") {
        tray.set_tooltip(Some(tip)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() {
    if handle_maintenance_args() {
        return;
    }
    let cli = parse_cli_args(std::env::args().skip(1));
    let start_minimized = cli.start_minimized && cli.deep_link.is_none();
    let initial_deep_link = cli.deep_link;

    tauri::Builder::default()
        .setup(move |app| {
            let data_dir: PathBuf = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from(".new-settings-data"));
            let core = AppCore::new(data_dir).expect("failed to initialize AppCore");
            app.manage(ManagedCore(Arc::new(core)));
            app.manage(StartupDeepLink(Mutex::new(initial_deep_link.clone())));

            // Self-heal after an upgrade or move: if the rudderset:// protocol,
            // the tray autostart entry or Rudderset shortcuts point at another
            // executable path, rewrite them to the running executable.
            std::thread::spawn(|| {
                let _ = new_settings_windows_integration::app_maintenance::heal_launch_paths();
            });

            // Build system tray icon immediately on launch
            let show_item = MenuItem::with_id(app, "show", "显示主窗口", true, None::<&str>)?;
            let settings_item = MenuItem::with_id(app, "settings", "软件设置", true, None::<&str>)?;
            let quit_item =
                MenuItem::with_id(app, "quit", "退出 Rudderset", true, None::<&str>)?;
            app.manage(TrayMenuItems {
                show: show_item.clone(),
                settings: settings_item.clone(),
                quit: quit_item.clone(),
            });
            let menu = Menu::with_items(app, &[&show_item, &settings_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::with_id("rudderset-tray")
                .tooltip("Rudderset — Windows 11 原生设置增强工具")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => show_main_window(app),
                    "settings" => {
                        show_main_window(app);
                        let _ = app.emit("rudderset://navigate-app-settings", ());
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| match event {
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                    | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } => {
                        show_main_window(tray.app_handle());
                    }
                    _ => {}
                });

            let tray_theme = system_tray_theme_mode();
            if let Some(icon) = load_tray_icon(&tray_theme) {
                tray_builder = tray_builder.icon(icon);
            } else if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            tray_builder.build(app)?;

            setup_win_i_takeover(app.handle());

            if start_minimized {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.emit("rudderset://close-requested", ());
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_hide_to_tray,
            app_exit,
            open_external_url,
            get_app_state,
            search_settings,
            list_settings_by_category,
            get_setting_detail,
            toggle_favorite,
            set_app_mode,
            create_operation_plan,
            create_one_click_integration_plan,
            confirm_and_execute_plan,
            list_snapshots,
            create_manual_snapshot,
            diff_snapshot,
            plan_snapshot_restore,
            list_audit_logs,
            list_operation_history,
            plan_restore_from_history,
            get_system_overview,
            get_advanced_snapshot,
            open_settings_uri,
            window_minimize,
            window_toggle_maximize,
            window_is_maximized,
            window_start_dragging,
            window_request_close,
            get_windows_theme_info,
            get_startup_deep_link,
            download_app_update,
            install_app_update,
            launch_app_uninstaller,
            set_tray_language,
            set_tray_theme,
            get_shell_file_icon
        ])
        .run(tauri::generate_context!())
        .expect("error while running Rudderset Tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimized_and_deep_link_cli_args() {
        let m = parse_cli_args(["--minimized"]);
        assert!(m.start_minimized);
        assert_eq!(m.deep_link, None);

        let dl = parse_cli_args(["rudderset://settings/network_and_internet"]);
        assert!(!dl.start_minimized);
        assert_eq!(
            dl.deep_link.as_deref(),
            Some("rudderset://settings/network_and_internet")
        );

        let both = parse_cli_args(["--minimized", "RUDDERSET://search?q=proxy"]);
        assert!(both.start_minimized);
        assert_eq!(both.deep_link.as_deref(), Some("RUDDERSET://search?q=proxy"));
    }
}
