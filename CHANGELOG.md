## 0.1.8

### Follow-up polish
- 口号「Your Windows, Your Control.」仅保留在关于页；侧栏与窗口标题不再重复。
- 启动项：懒加载真实应用图标（失败则字母回退）；只读列举应用启动任务与登录/开机计划任务。
- 本机/中高影响启动项走变更预览；当前用户低影响项一键切换并提供数秒撤销。
- 托盘改用随系统浅/深色切换的单色图标；安装包版本信息资源语言改为简体中文（2052）。

### UI polish — 2026-12-29
- Empty search shows suggestions and recent queries; browse diagnostics moved into a fold.
- Human-readable current values for CABC brightness, power timeouts, select wire values, Win+I and Windows Update status.
- Registry/UI branding migrated from NewSettings to Rudderset (with legacy key migration).
- Softened replacement-center copy; Start Menu shortcut wording; tray card copy.
- Title bar shows only Rudderset; appearance controls moved into an Appearance menu with named accents.
- Standard setting cards keep name, risk dot and control; registry/Setting ID live under Details with copy.
- System subcategory hub uses per-subcategory icons, short blurbs, and Windows 11-like order.
- Sidebar category counts follow Standard/Advanced visibility (advanced_only excluded in Standard).
- Startup list shows display name, publisher, impact and Copy path; machine/medium-high items use preview confirm; current-user low-impact items one-click with undo.
- Windows Update admin hint moved to Install; last check time persisted under HKCU\Software\Rudderset.
- Wordless symbol icons for small sizes; version resource language set to zh-CN (0x0804).
- Version bump to 0.1.8.

## Unreleased — real-Windows fix (Zero CMD popups + Instant non-blocking startup + Modern HiDPI Installer, 2026-12-26 Asia/Shanghai)

## 0.1.7 — 2026-12-29

- **In-app native replacements (0 URI-jump items remaining)**:
  - Focus Assist / Do Not Disturb & Focus Sessions: switch Off / Priority / Alarms in-app via Windows Notification settings with read-back verification, plus an in-app Focus Session countdown timer that auto-enables and restores Do Not Disturb.
  - Xbox Networking: in-app Internet, Xbox Live, Teredo/NAT, and Xbox services diagnostics with one-click Teredo & networking repair.
  - Installed Fonts & Font Manager: searchable font list with live customizable sample text preview, System/User scope badges, per-user font install (`HKCU` + `AddFontResourceW`), and user-font uninstall.
  - Disk Cleanup: real in-app byte-size scan and selectable cleaning for User Temp, Windows Temp, Recycle Bin (`SHQueryRecycleBinW` / `SHEmptyRecycleBinW`), Thumbnail Cache, Windows Update Download Cache, and Delivery Optimization Cache.
  - Troubleshooters: in-app diagnostic & repair packs for Network, Audio, Windows Update, Bluetooth, and Print Spooler (no `msdt.exe`).
  - Multiple Displays Projection: direct Win32 `QueryDisplayConfig` / `SetDisplayConfig` topology read & switch (no `DisplaySwitch.exe`).
- **In-place Apps > Startup & Installed Apps**:
  - Replaced the Startup Apps stub card with a live searchable/sortable Startup Apps list and direct ON/OFF switches backed by Windows `StartupApproved`.
  - Embedded searchable Installed Apps list with version, publisher, and Uninstall launcher directly inside Apps > Installed apps.
- **Windows 11 Subcategory Alignment & Grouping Fix**:
  - Merged duplicate subcategories and moved misplaced subcategories to their real Windows 11 locations.
  - Scoped `categoryNav.ts` Level-3 grouping rules by subcategory to prevent cross-subcategory regex collisions.
- **Honest OS-lock notices**: clearly documented Windows 11 OS/kernel protections for Default Apps (`UCPD.sys` / `UserChoice`), Reset this PC (WinRE), and new Bluetooth/BLE device pairing.
- **Responsive layout fix for narrow windows**:
  - Setting cards no longer print raw structured backend payloads (for example `startup_items: count=8; items=...||...`) on the "当前：" line. Startup items, installed apps, fonts, disk cleanup, troubleshooters, Xbox networking, focus sessions, Windows Update, and other structured payloads now show a short Chinese/English summary such as "8 项启动项（已启用 6 项）" / "8 startup items (6 enabled)". Search results, the command palette, operation history, and snapshot diffs use the same summaries.
  - Endpoint cards (Startup, Installed apps, Fonts, Disk Cleanup, and similar panels) no longer size themselves to their longest unwrapped text. Long paths and commands are ellipsized, and switches, uninstall buttons, and other controls stay inside the card and the window.

- Version bump to 0.1.7.

## 0.1.6 — 2026-12-28

### Added
- In-app Windows Update status panel for `update.windows_update_uri`: WUA COM check/list/install for all pending updates (`IsInstalled=0 and IsHidden=0`), with status chips (已是最新 / 有 N 个更新 / 未检查 / 错误), per-update Install, and Install all.
- Readable in-app update history panel for `update.history_uri` (WUA QueryHistory).

### Changed
- `update.windows_update_uri` is no longer UsoClient / System Settings as the primary UX; system page remains a labeled fallback only.
- Version bump to 0.1.6.

### Uninstall and self-update (local, not pushed)
- Uninstaller now closes Rudderset and runs `Rudderset.exe --uninstall-cleanup` before deleting files: removes `HKCU\Software\Rudderset`, `HKCU\Software\NewSettings`, `HKCU\Software\Classes\rudderset`, Run value `NewSettings`, Rudderset shortcuts (including the integration Start Menu `Rudderset.lnk` and taskbar pin copy), `%APPDATA%\dev.gxyt.rudderset`, `%LOCALAPPDATA%\dev.gxyt.rudderset`, `%APPDATA%\Rudderset`, `%APPDATA%\NewSettings` and `%TEMP%\RuddersetUpdate`. NSIS also clears the per-user keys itself as a fallback and removes the install directory recursively.
- If Rudderset owns the Windows Update permanent-pause overlay (`RuddersetAuNoAutoOwned`), uninstall restores the previous `NoAutoUpdate` (or deletes it if it did not exist) and clears the markers; if admin rights are missing it asks for elevation once. Log: `%TEMP%\rudderset-uninstall-cleanup.log`.
- App settings → 关于与更新: “检查更新” still queries GitHub releases; when a newer release has a `Rudderset-Setup-*.exe` asset, “下载更新” downloads it in the background, checks size and PE header, then “安装并重启” starts the installer after Rudderset exits.
- Installer upgrade closes a running Rudderset, refreshes DisplayVersion, deletes leftover `rudderset-server.exe`, keeps app data, and rewrites existing `rudderset://` and autostart commands to the install path.
- On startup Rudderset rewrites existing protocol, autostart and shortcut targets if they point to a different executable path.
- App settings → 关于: “卸载并清除全部数据” launches `Uninstall.exe`.


- **Zero CMD/PowerShell console popups**:
  - Added `hidden_command()` (`CREATE_NO_WINDOW = 0x0800_0000` on Windows) in `crates/windows-integration/src/lib.rs`.
  - Replaced all 50 `std::process::Command::new` calls across `windows_native.rs` (11), `windows_managed_ops.rs` (37), and `windows_endpoints.rs` (2) so background CLI invocations never flash console windows.
- **Eliminated startup freeze ("打开后未响应")**:
  - Converted all 19 Tauri commands in `src-tauri/src/main.rs` from synchronous main-thread handlers to `async fn` + `tauri::async_runtime::spawn_blocking` backed by `Arc<AppCore>`.
  - Added `powercfg_cache.rs` (with unit tests): coalesces all 14 `powercfg.exe` reads (`power_plan`, `VIDEOIDLE`, `STANDBYIDLE`, `HIBERNATEIDLE`, `DISKIDLE`, `LIDACTION`, `PBUTTONACTION`, `SBUTTONACTION`) into ONE cached `powercfg /query SCHEME_CURRENT` call (60s TTL, invalidated immediately on write).
  - Added `read_setting_fast()` + 60s TTL slow-probe cache on `WindowsNativeProvider`: bulk startup (`list_settings_by_category(None)`), first-launch baseline snapshot (`read_all_recoverable`), and search (`search_settings`) spawn **0** external subprocesses (microsecond Registry/SPI reads only).
  - `system_overview()` now refreshes only CPU + Memory instead of enumerating all processes twice; `App.tsx` lazily loads category live probes on tab switch and `getAdvancedSnapshot()` only when opening Advanced view.
- **Modern HiDPI Simplified Chinese Installer (`portable-win/rudderset.nsi`)**:
  - Upgraded to Modern UI 2 (`MUI2.nsh`), `Unicode True`, `ManifestDPIAware true`, `SimpChinese`, custom Rudderset `icon.ico`, localized Welcome / Directory / InstFiles / Finish (with checked-by-default "立即启动 Rudderset") + clean Uninstaller & Uninstall registry metadata.

## Unreleased — local upgrade (+8 Native settings -> Native 312 / Total 400 + Cross-Compile Hygiene, 2026-12-25 Asia/Shanghai)

- **+8 Native Windows 11 settings** (catalog **400** total: **312 Native**, 64 Managed, 19 ReadOnly, 3 Uri, 1 AppPreference, 1 Unsupported; chunked in `push_catalog_chunk_17`):
  - **Network & internet > Proxy**: `network.proxy_pac_url` (`HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\AutoConfigURL`, empty string deletes value, non-empty writes & verifies readback).
  - **Personalization > File Explorer**: `personalization.explorer_show_status_bar` (`ShowStatusBar`), `personalization.explorer_auto_type_behavior` (`TypeAhead`: `0`=select typed item / `1`=type into search box).
  - **Accessibility (Win32 SPI)**: `accessibility.high_contrast_hotkey` (`SPI_GET/SETHIGHCONTRAST` `HCF_HOTKEYACTIVE`), `accessibility.mouse_keys_hotkey` (`MKF_HOTKEYACTIVE`), `accessibility.sticky_keys_indicator` (`SKF_INDICATOR`), `accessibility.mouse_keys_indicator` (`MKF_INDICATOR`).
  - **System > Remote Desktop**: `system.remote_desktop_nla` (`HKLM\SYSTEM\CurrentControlSet\Control\Terminal Server\WinStations\RDP-Tcp\UserAuthentication`, Admin).
- **Cross-compile warning hygiene**: eliminated the remaining `x86_64-pc-windows-gnu` compiler warnings in `crates/windows-integration` (`lib.rs` `data_dir` on Windows, `list_local_users_summary` / `list_printers_summary`).

## Unreleased — local upgrade (Search/CommandPalette UX + 11 Native settings -> Native 304, 2026-12-25 Asia/Shanghai)

- **Search & CommandPalette UX (suggestions #60 / #61)**:
  - `GlobalSearchView.tsx` & `CommandPalette.tsx`: distinct color-coded implementation status badges (`statusBadgeMeta`), explicit `需管理员` permission badge (`needsAdminPermission`), live current value + source hint + restart indicator, and compact-density row styling.
  - `CommandPalette.tsx`: added `ArrowUp` / `ArrowDown` / `Enter` keyboard navigation for instant direct jump to settings.
  - Added 2 Vitest unit tests in `apps/desktop/src/__tests__/uiPrefs.test.ts` (22 total).
- **Catalog +11 Native** (total **392**): Native **304** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1** (chunked into `push_catalog_chunk_16`).
  - `system.power_button_action` / `system.power_button_action_battery` — `powercfg SUB_BUTTONS PBUTTONACTION` (AC/DC 0–3), readback
  - `system.sleep_button_action` / `system.sleep_button_action_battery` — `powercfg SUB_BUTTONS SBUTTONACTION` (AC/DC 0–3), readback
  - `time.long_time_format` — `Control Panel\International\sTimeFormat`, readback
  - `time.long_date_format` — `Control Panel\International\sLongDate`, readback
  - `accessibility.sticky_keys_lock_twice` — `SPI_GET/SETSTICKYKEYS` `SKF_TRISTATE` (`0x80`), readback
  - `accessibility.sticky_keys_turn_off_two_keys` — `SPI_GET/SETSTICKYKEYS` `SKF_TWOKEYSOFF` (`0x100`), readback
  - `accessibility.mouse_keys_ctrl_shift` — `SPI_GET/SETMOUSEKEYS` `MKF_MODIFIERS` (`0x40`), readback
  - `accessibility.mouse_keys_numlock_mode` — `SPI_GET/SETMOUSEKEYS` `MKF_REPLACENUMBERS` (`0x80`), readback
  - `personalization.desktop_show_icons` — `Explorer\Advanced\HideIcons` (inverted), readback
- Skipped (honesty): `personalization.explorer_double_click_open` (`Explorer\ShellState` is an undocumented binary struct; not edited blindly).
- Remaining honest URI: `system.focus_assist`, `system.focus_session_duration`, `gaming.xbox_networking`.
- Tests: `cargo test --workspace --offline` **70 passed, 0 warnings**; desktop `vitest` **22 passed**; `tsc --noEmit && vite build` clean.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, `WebView2Loader.dll`, `rudderset-server.exe`, NSIS `Rudderset-Setup-0.1.0.exe` (23:05 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches `SystemSettings.exe` / user PC.

## Unreleased — local upgrade (+8 Native settings + HomeDashboard recent history/counts + compact dashboard, 2026-12-25 Asia/Shanghai)

- **Catalog +8 Native** (total **381**): Native **293** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1** (chunked into `push_catalog_chunk_15`).
  - `devices.let_windows_manage_default_printer` — `Windows NT\CurrentVersion\Windows\LegacyDefaultPrinterMode` (inverted), readback
  - `time.first_day_of_week` — `Control Panel\International\iFirstDayOfWeek` (0–6 select), readback
  - `time.short_time_format` — `Control Panel\International\sShortTime` (presets), readback
  - `time.short_date_format` — `Control Panel\International\sShortDate` (presets), readback
  - `time.measurement_system` — `Control Panel\International\iMeasure` (0=Metric / 1=U.S.), readback
  - `accessibility.magnifier_increment` — `ScreenMagnifier\ZoomIncrement` (5–400 select), readback
  - `system.remote_assistance` — `HKLM\...\Control\Remote Assistance\fAllowToGetHelp` (Admin), readback
  - `network.proxy_bypass_local` — `Internet Settings\ProxyOverride` (`<local>` token toggle preserving existing hosts; pure helper + unit test in `proxy_override_format.rs`), readback
- **HomeDashboard & UX**:
  - Added recent operation history quick cards (previous → new value + restore badge + jump to `操作历史`) and dynamic honest catalog totals on `HomeDashboard.tsx`.
  - Extended `.density-compact` spacing to dashboard hero, stats grid, metric cards, and recent history cards.
  - Synced `docs/WINDOWS_SETTINGS_CATALOG.md` to 381 items (Native 293).
- Skipped (honesty): `devices.download_over_metered_connections` (`CostedNetworkPolicy` DWORD semantics not confirmed from primary source); `personalization.taskbar_use_small_icons` (removed in Win11); already-present items (`shake_minimize`, `power_fast_startup`, `mono_audio`, `desktop_icon_*`, `notifications_settings`) not duplicated.
- Remaining honest URI: `system.focus_assist`, `system.focus_session_duration`, `gaming.xbox_networking`.
- Tests: `cargo test --workspace --offline` **70 passed, 0 warnings**; desktop `vitest` **20 passed**; `tsc --noEmit && vite build` clean.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, `WebView2Loader.dll`, `rudderset-server.exe`, NSIS `Rudderset-Setup-0.1.0.exe` (23:01 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches `SystemSettings.exe` / user PC.

## Unreleased — local upgrade (0-warning Rust hygiene + catalog chunking + 7 Native settings + UI memoization + docs sync, 2026-12-25 Asia/Shanghai)

- **Rust test & warning hygiene**:
  - Fixed duplicate `#[test]` on `volume_mixer_restores_previous_volume_and_mute` and added missing `#[test]` on `bluetooth_discover_is_not_restorable` in `crates/windows-integration/src/history_restore.rs` (now 69 distinct passing tests instead of 68 + 1 duplicate).
  - Added `#![cfg_attr(not(windows), allow(dead_code))]` in `crates/windows-integration/src/windows_tethering.rs` and moved test-only `uuid` to `[dev-dependencies]` in `crates/audit-log/Cargo.toml` → **0 warnings** on Linux `cargo test --workspace --offline`.
  - Chunked `build_catalog_items()` into `#[inline(never)]` 25-item helpers in `crates/settings-catalog/src/lib.rs` to eliminate debug-build stack overflow as catalog grew past 370 items.
- **Catalog +7 Native** (total **373**): Native **285** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `update.get_latest_updates_asap` — `HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings\IsContinuousInnovationOptedIn` (Admin), readback
  - `update.metered_download` — `HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings\AllowAutoWindowsUpdateDownloadOverMeteredNetwork` (Admin), readback
  - `accessibility.magnifier_invert_colors` — `HKCU\Software\Microsoft\ScreenMagnifier\Invert`, readback
  - `accessibility.magnifier_smooth_edges` — `HKCU\Software\Microsoft\ScreenMagnifier\UseBitmapSmoothing`, readback
  - `accessibility.narrator_verbosity` — `HKCU\Software\Microsoft\Narrator\NoRoam\UserVerbosityLevel` (1–5 select), readback
  - `privacy.app_launch_tracking` — `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_TrackProgs`, readback
  - `privacy.language_list_access` — `HKCU\Control Panel\International\User Profile\HttpAcceptLanguageOptOut` (inverted), readback
- **UI & Docs**:
  - Memoized category filtering, subcategory grouping, and quick-settings derivation with `useMemo` in `apps/desktop/src/App.tsx`.
  - Synced `docs/WINDOWS_SETTINGS_CATALOG.md` with exact catalog counts (373) and recent additions.
- Skipped (honesty): `update.receive_other_ms_products` (requires `Microsoft.Update.ServiceManager` COM); `update.restart_asap` (already covered by `IsExpedited` / `RestartNotificationsAllowed2`); `accessibility.text_cursor_indicator_color` (`IndicatorColor` byte order not verified from primary `.reg`); `accessibility.narrator_cursor_highlight` (unconfirmed); `personalization.taskbar_copilot` (obsolete across 24H2); `privacy.settings_suggested_content` (already in catalog).
- Remaining honest URI: `system.focus_assist`, `system.focus_session_duration`, `gaming.xbox_networking`.
- Tests: `cargo test --workspace --offline` **69 passed, 0 warnings**; desktop `vitest` **20 passed**; `tsc --noEmit && vite build` clean.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, `WebView2Loader.dll`, `rudderset-server.exe`, NSIS `Rudderset-Setup-0.1.0.exe` (22:55 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches `SystemSettings.exe` / user PC.

## Unreleased — local upgrade (desktop compact density + split view + history filters + 8 Native settings, 2026-12-25 Asia/Shanghai)

- **Desktop UX (`apps/desktop`)**:
  - Compact desktop density mode (suggestion #58): persistent `标准密度 / 紧凑密度` toggle in topbar applying `.density-compact` across layout, sidebar, cards, and history rows.
  - Side-by-side split view (suggestion #59): `并排对照` toggle on regular category pages with independent secondary category selector, clean single-column fallback below 1120px, preserving `Ctrl+K` and deep-link focus.
  - Operation history quick filtering & restore clarity: status filter tabs (`全部 / 可一键恢复 / 已回滚 / 执行失败`), search across title/ID/details/values, clear-filters button, and explicit `变更前 → 变更后` + restore state badges.
  - Added `apps/desktop/src/uiPrefs.ts` and 7 new Vitest unit tests (`apps/desktop/src/__tests__/uiPrefs.test.ts`).
- **Catalog +8 Native** (total **366**): Native **278** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `gaming.capture_video_fps` — `GameDVR\VideoEncodingFrameRateMode` (0=30fps / 1=60fps), readback
  - `gaming.capture_video_quality` — `GameDVR\VideoEncodingBitrateMode` (2=Standard / 1=High), readback
  - `gaming.capture_mouse_cursor` — `GameDVR\CursorCaptureEnabled`, readback
  - `gaming.capture_max_duration` — `GameDVR\MaximumRecordLength` (`REG_QWORD` 100ns: 30m/1h/2h/4h), readback
  - `accessibility.text_cursor_indicator_size` — `Accessibility\CursorIndicator\IndicatorType` (1–5), readback
  - `devices.mouse_snap_to_default_button` — `SystemParametersInfoW(SPI_GET/SETSNAPTODEFBUTTON)`, readback
  - `time.typing_multilingual_suggestions` — `Input\Settings\MultilingualEnabled`, readback
  - `time.typing_space_after_suggestion` — `TabletTip\1.7\EnableHwkbInsertSpace`, readback
- History: `PreviousValue` restore enabled for all 8 new Native items.
- Skipped (honesty): `gaming.capture_background_recording` (already covered by `gaming.captures_uri` / `gaming.game_bar`); `accessibility.text_cursor_indicator_color` (`IndicatorColor` byte order not definitively verified this pass); `time.typing_autocorrect_hw` (already covered by `time.typing_autocorrect`).
- Remaining honest URI: `system.focus_assist`, `system.focus_session_duration`, `gaming.xbox_networking`.
- Tests: `cargo test --workspace --offline` **69 passed**; desktop `vitest` **20 passed**; `tsc --noEmit && vite build` clean.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, `WebView2Loader.dll`, `rudderset-server.exe`, NSIS `Rudderset-Setup-0.1.0.exe` (22:49 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches `SystemSettings.exe` / user PC.

## Unreleased — local upgrade (solid-color no side-effect + SoundSentry visual alerts + Native batch, 2026-12-25 Asia/Shanghai)

- **Fixes / honesty**:
  - `personalization.background_solid_color` now writes only `Control Panel\Colors\Background` — no longer forces `BackgroundType=1` or DesktopSpotlight `EnabledState=0` (use `personalization.background_type` for mode). Restoring PreviousValue color no longer leaves wallpaper type changed.
  - `accessibility.visual_alerts` rewritten to real Sound Sentry (`SoundSentry\Flags` + `WindowsEffect` REG_SZ) with readback; stopped misusing `MessageDuration` as flash mode.
  - `system.clipboard_sync` hint corrected to `EnableCloudClipboard` (was wrongly citing EnableClipboardHistory).
  - `accessibility.mouse_pointer_size` hint corrected to `Accessibility\CursorSize` (matches writer; not CursorBaseSize).
  - `accessibility.captions` left as 「辅助功能 CaptionsOn」— still not verified as Live Captions master.
- **Catalog +8 Native** (total **358**): Native **270** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `system.notification_duration` — Accessibility\MessageDuration seconds select, readback
  - `accessibility.narrator_autostart` — Narrator\NoRoam\AutoStart, readback
  - `accessibility.narrator_keyboard_shortcut` — WinEnterLaunchEnabled, readback
  - `system.clipboard_suggested_actions` — SmartClipboard\Disabled (inverted), readback
  - `privacy.search_highlights` — SearchSettings\IsDynamicSearchBoxEnabled, readback
  - `accessibility.text_cursor_thickness` — Desktop\CaretWidth 1–20, readback
  - `devices.mouse_horizontal_scroll` — Desktop\WheelScrollChars, readback
  - `personalization.taskbar_touch_keyboard_icon` — TabletTip TipbandDesiredVisibility 0/1/2, readback
- History: PreviousValue restore for new/recoverable Native items above (and visual_alerts).
- Skipped: live captions master; pen barrel/shortcut actions (no confirmed stable HKCU this pass); DO bandwidth limits; power mode in-app write beyond Managed; Reset this PC never resets.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **69 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe (22:41 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (Start ShowFrequentList honesty + recent section + lock notifications + slideshow shuffle/solid + LiveCaptions filter/style + pen-as-mouse, 2026-12-25 Asia/Shanghai)

- **Honesty**:
  - `accessibility.captions` → 「辅助功能 CaptionsOn」— not verified as Win11 Live Captions master toggle (windowspage live-captions tutorial has no CaptionsOn); Live Captions prefs under LiveCaptions\UI / ClosedCaptioning.
  - `personalization.start_show_most_used` now writes `Start\ShowFrequentList` (Win11 most-used), not `Start_TrackProgs` (app-launch tracking / Win10-oriented).
  - `system.notifications_settings` → 「在锁定屏幕上显示通知」; primary path Notifications\Settings\ALLOW_TOASTS_ABOVE_LOCK (+ sync LockScreenToastEnabled).
  - Kept `personalization.start_show_recently_added` on `Start\ShowRecentList`.
- **Catalog +7 Native** (total **350**): Native **262** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `personalization.start_show_recent_section` — Start\ShowRecentSection, readback
  - `system.notifications_lock_critical` — ALLOW_CRITICAL_TOASTS_ABOVE_LOCK, readback
  - `personalization.background_slideshow_shuffle` — Desktop Slideshow\Shuffle, readback
  - `personalization.background_solid_color` — Colors\Background (+ BackgroundType=1), readback
  - `accessibility.live_captions_profanity_filter` — LiveCaptions\UI\ProfanityFilterOn, readback
  - `accessibility.caption_style` — ClosedCaptioning CurrentSelectedTheme CLSID select, readback
  - `devices.pen_as_mouse` — PenInteractionModel, readback
- Skipped: live captions master on/off (no stable CaptionsOn mapping); ignore-touch-when-using-pen (TouchGate is touchscreen gate, not palm rejection); lock-screen personalization type / status apps / SID sign-in bg; DO download limits; mouse tilt-wheel; touch-keyboard-when-no-keyboard (distinct path unclear).
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **69 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe (22:36 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (honesty retitles + touchpad gestures/speed/sensitivity + background type/interval + Start recently added + magnifier view, 2026-12-25 Asia/Shanghai)

- **Honesty retitles (same ids)**:
  - `devices.touchpad_uri` → 「有鼠标时保持触摸板开启」 — real key LeaveOnWithMouse (not touchpad master/gestures).
  - `accessibility.captions` → 「实时字幕」 — real key CaptionsOn on/off preference (not caption style); URI now livecaptions; write+readback.
- **Catalog +10 Native** (total **343**): Native **255** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `devices.touchpad_cursor_speed` — PrecisionTouchPad CursorSpeed (Settings 1–10 ↔ reg ×2), readback
  - `devices.touchpad_sensitivity` — AAPThreshold 0–3 select, readback
  - `devices.touchpad_three_finger_tap` / `four_finger_tap` — Three/FourFingerTapEnabled 0–4, readback
  - `devices.touchpad_three_finger_swipe` / `four_finger_swipe` — Three/FourFingerSlideEnabled 0–3, readback
  - `personalization.background_type` — Explorer Wallpapers BackgroundType + DesktopSpotlight EnabledState, readback
  - `personalization.background_slideshow_interval` — Desktop Slideshow Interval (ms presets), readback
  - `personalization.start_show_recently_added` — Start\ShowRecentList (user toggle, not policy HideRecentlyAddedApps), readback
  - `accessibility.magnifier_view_mode` — MagnificationMode 1/2/3, readback
- History: PreviousValue restore for all new/retitled recoverable Native items.
- Skipped (honesty): mouse pointer color (CursorColor alone does not regenerate cursor files); lock-screen background on sign-in (SID-scoped HKLM SystemProtectedUserData); lock-screen status apps; night light strength/schedule (CloudStore); Explorer Wallpapers BackgroundSlideShowInterval (Interval under Desktop Slideshow is the documented ms path used instead).
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **69 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe (22:30 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (graphics Auto HDR/VRR/windowed + a11y magnifier/narrator/color-filter/live-captions + pen suggestions, 2026-12-25 Asia/Shanghai)

- **Catalog +15 Native** (total **333**): Native **245** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `system.graphics_auto_hdr` — DirectXUserGlobalSettings AutoHDREnable, readback
  - `system.graphics_windowed_optimizations` — SwapEffectUpgradeEnable, readback
  - `system.graphics_vrr` — VRROptimizeEnable, readback
  - `accessibility.color_filter_type` — ColorFiltering FilterType select, readback
  - `accessibility.color_filter_hotkey` — HotkeyEnabled (Win+Ctrl+C), readback
  - `accessibility.magnifier_zoom` — ScreenMagnifier Magnification 100–1600, readback
  - `accessibility.magnifier_follow_mouse` / `follow_focus` / `follow_caret` / `follow_narrator` — Follow*, readback
  - `accessibility.narrator_speech_speed` / `speech_pitch` / `speech_volume` — Narrator Speech*, readback
  - `accessibility.live_captions_audio` — LiveCaptions UI AudioCaptureMode, readback
  - `devices.pen_app_suggestions` — PenWorkspaceAppSuggestionsEnabled, readback
- HAGS (`system.graphics_settings` / `gaming.graphics_uri`) already present — not duplicated.
- History: PreviousValue restore for all new Native items.
- Skipped this round (honesty): night light strength/schedule; background type/slideshow; Start recently added apps; touchpad sensitivity/cursor speed/on-off; three/four-finger gestures; pointer color; lock-screen status apps; Shell Handwriting (path not confirmed this round).
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **69 passed** (incl. 4 DirectXUserGlobalSettings parser tests); desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe (22:19 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (tips/chat/silent-apps + filter/sticky/toggle/mouse-keys extras + pointer scheme, 2026-12-25 Asia/Shanghai)

- **Catalog +14 Native** (total **318**): Native **230** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `system.tips_and_suggestions` — SubscribedContent-338389Enabled, readback（通知：使用提示）
  - `system.setup_suggestions` — ScoobeSystemSettingEnabled, readback（完成设备设置建议）
  - `privacy.silent_app_install` — SilentInstalledAppsEnabled, readback
  - `personalization.taskbar_chat` — TaskbarMn, readback（较新系统可能无聊天 UI）
  - `accessibility.filter_keys_hotkey` / `filter_keys_sound` / `filter_keys_mode` / `filter_keys_time_ms` — SPI FILTERKEYS flags/timings, readback
  - `accessibility.sticky_keys_hotkey` / `sticky_keys_sound` — SPI STICKYKEYS flags, readback
  - `accessibility.toggle_keys_hotkey` — SPI TOGGLEKEYS flag, readback
  - `accessibility.mouse_keys_max_speed` / `mouse_keys_accel` — SPI MOUSEKEYS, readback
  - `devices.mouse_pointer_scheme` — Cursors Schemes + SPI_SETCURSORS, readback（非 Win11 彩色指针）
- **Honesty / search**: `time.typing_uri` 标题与别名改为「物理键盘文本建议」（仍为 Native 开关，不是 URI 跳转）。
- Suggestion extras already present (not duplicated): `update.pause_updates` indefinite；operation history restore；search aliases on new items.
- History: PreviousValue restore for all new Native items.
- Skipped this round (honesty): night light strength/schedule (CloudStore); desktop background type/slideshow; Start recently added apps; touchpad sensitivity/cursor speed/on-off; three/four-finger gestures; mouse pointer **color** (scheme only); lock-screen status apps (CloudStore).
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe (22:13 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (Explorer/Peek/mouse/NumLock/welcome/recycle + hibernate/disk + UI deep-link, 2026-12-25 Asia/Shanghai)

- **Catalog +11 Native** (total **304**): Native **216** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `personalization.explorer_full_path_title` — CabinetState FullPath, readback（文件夹选项）
  - `personalization.explorer_show_comp_color` — ShowCompColor, readback
  - `personalization.taskbar_desktop_peek` — DisablePreviewDesktop inverted, readback
  - `devices.mouse_scroll_inactive_windows` — MouseWheelRouting 2/1, readback
  - `devices.numlock_on_startup` — InitialKeyboardIndicators 2/0, readback（下次登录）
  - `system.windows_welcome_experience` — SoftLandingEnabled, readback（通知）
  - `system.recycle_confirm_delete` — ConfirmFileDelete, readback（回收站）
  - `system.power_hibernate_timeout` / `_battery` — powercfg hibernate-timeout-ac/dc, readback
  - `system.power_disk_timeout` / `_battery` — powercfg disk-timeout-ac/dc, readback
- **UI (code-verified)**:
  - Search + Ctrl+K palette deep-link to the exact setting (scroll + `.setting-card-focus`), not only its category.
  - Merged split System subcategories 「电源」→「电源和电池」; 「屏幕」→「显示」; Lock screen EN case; 「打印机」→「打印机和扫描仪」.
  - Search status filter adds UNSUPPORTED; Start_TrackDocs aliases improved for 「最近打开的项目」.
- History: PreviousValue restore for all new Native items.
- Skipped this round (honesty): night light strength/schedule (CloudStore); desktop background type; Start recently added apps; touchpad sensitivity/cursor speed/on-off; three/four-finger gestures; mouse pointer color/style.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe (22:05 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (Explorer info tip/nav + precision touchpad gestures + capture audio + audio description, 2026-12-25 Asia/Shanghai)

- **Catalog +10 Native** (total **293**): Native **205** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `personalization.explorer_show_info_tip` — ShowInfoTip, readback（文件夹选项）
  - `personalization.explorer_nav_show_all_folders` — NavPaneShowAllFolders, readback
  - `personalization.explorer_nav_show_libraries` — NavPaneShowLibraries, readback
  - `devices.touchpad_two_finger_tap` — TwoFingerTapEnabled, readback
  - `devices.touchpad_tap_and_drag` — TapAndDrag, readback
  - `devices.touchpad_two_finger_scroll` — PanEnabled, readback
  - `devices.touchpad_pinch_zoom` — ZoomEnabled, readback
  - `devices.touchpad_right_click_zone` — RightClickZoneEnabled, readback
  - `gaming.capture_audio` — GameDVR AudioCaptureEnabled, readback（与 HistoricalCapture 分开）
  - `accessibility.audio_description` — SPI_GET/SETAUDIODESCRIPTION.Enabled, readback
- **Touchpad write honesty**: PrecisionTouchPad bool helper now writes `0xffffffff` for on (Settings REG convention); readback still non-zero=on.
- History: PreviousValue restore for all new Native items.
- Placement: File Explorer folder options; Touchpad; Gaming Captures; Accessibility Hearing.
- Skipped this round (honesty): night light strength/schedule (CloudStore); desktop background type picture/solid/slideshow; Start recently added apps; touchpad sensitivity (AAPThreshold / SPI sensitivityLevel version-gated); touchpad cursor speed (range not locked); touchpad on/off (SPI status field); three/four-finger gestures (undocumented settings cache COM); mouse pointer color/style (no stable simple path taken).
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe (21:57 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (DST honesty + time zone picker + battery timeouts + Explorer/touchpad natives, 2026-12-25 Asia/Shanghai)

- **Honesty fix**: `time.auto_dst` — removed HKLM `DynamicDaylightTimeDisabled` write fallback after `tzutil /s`. Success now requires the post-tzutil readback of that flag to match; no registry-only Native success path.
- **UX**: `time.time_zone` — Text box → Select of 142 Windows time zone key names (CLDR windowsZones); write still `tzutil /s` + TimeZoneKeyName readback; Windows validates HKLM Time Zones\\{id} exists.
- **Catalog +8 Native** (total **283**): Native **195** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `system.power_screen_timeout_battery` — powercfg monitor-timeout-dc, readback
  - `system.power_sleep_timeout_battery` — powercfg standby-timeout-dc, readback
  - `personalization.explorer_show_drive_letters` — ShowDriveLettersFirst (2=never), readback
  - `personalization.explorer_folder_size_tip` — FolderContentsInfoTip, readback
  - `personalization.explorer_nav_expand_to_current` — NavPaneExpandToCurrentFolder, readback
  - `personalization.explorer_hide_protected_os` — ShowSuperHidden (hide=0), readback; distinct from Hidden
  - `devices.touchpad_tap` — PrecisionTouchPad TapsEnabled, readback
  - `devices.touchpad_reverse_scrolling` — ReverseScrollingDirection, readback
- History: PreviousValue restore for all new Native items.
- Placement: Power (battery vs plugged-in); File Explorer folder options; Touchpad; Date & time.
- Skipped this round (honesty): night light strength/schedule (settings CloudStore blob not authoritatively R/W here); desktop background type picture/solid/slideshow (not stable/restorable like fit/path); Start recently added apps (unstable user/policy key); touchpad sensitivity (AAPThreshold not taken as clearly authoritative this round).
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe (21:52 Asia/Shanghai).
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (Explorer folder options + underline access keys + time zone/DST, 2026-12-25 Asia/Shanghai)

- **Catalog +13 Native** (total **275**): Native **187** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `personalization.explorer_show_recent` — ShowRecent, readback（文件夹选项）
  - `personalization.explorer_show_frequent` — ShowFrequent, readback（文件夹选项）
  - `personalization.explorer_show_office_files` — ShowCloudFilesInQuickAccess, readback（文件夹选项）
  - `personalization.explorer_separate_process` — SeparateProcess, readback（文件夹选项）
  - `personalization.explorer_restore_folders` — PersistBrowsers, readback（文件夹选项）
  - `personalization.explorer_icons_only` — IconsOnly, readback（文件夹选项）
  - `personalization.explorer_thumbnail_icon` — ShowTypeOverlay, readback（文件夹选项）
  - `personalization.explorer_hide_empty_drives` — HideDrivesWithNoMedia, readback（文件夹选项）
  - `personalization.explorer_sharing_wizard` — SharingWizardOn, readback（文件夹选项）
  - `personalization.explorer_sync_provider_notifications` — ShowSyncProviderNotifications, readback（文件夹选项）
  - `accessibility.underline_shortcuts` — SPI_GET/SETKEYBOARDCUES, readback
  - `time.time_zone` — TimeZoneKeyName + tzutil /s, Admin, readback
  - `time.auto_dst` — DynamicDaylightTimeDisabled + tzutil `_dstoff`, Admin, readback
- History: PreviousValue restore for all new Native items.
- Placement: File Explorer subcategory（诚实标注来自文件夹选项）; Accessibility > Keyboard; Time & language > Date & time.
- Skipped this round (honesty): Start recently added apps（不稳定用户/策略键）; Explorer preview pane（按文件夹 bags）; country/region GeoID beyond LocaleName.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (battery % + mouse trails/sonar/vanish + auto accent + wallpaper fit + notif sound + virtual desktops + default terminal, 2026-12-25 Asia/Shanghai)

- **Catalog +10 Native** (total **262**): Native **174** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `system.battery_percentage` — IsBatteryPercentageEnabled, readback
  - `devices.mouse_pointer_trails` — MouseTrails + SPI_SETMOUSETRAILS (off/short/long), readback
  - `devices.mouse_hide_while_typing` — MouseVanish + SPI_SETMOUSEVANISH, readback
  - `devices.mouse_pointer_sonar` — SPI_GET/SETMOUSESONAR (no UserPreferencesMask bit edits), readback
  - `personalization.auto_accent_color` — AutoColorization, readback
  - `personalization.wallpaper_fit` — WallpaperStyle + TileWallpaper (fill/fit/stretch/tile/center/span) + SPI refresh, readback; path setter no longer forces Fill
  - `system.notifications_sound` — NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND, readback (lock-screen toasts already system.notifications_settings)
  - `system.virtual_desktop_taskbar` — VirtualDesktopTaskbarFilter (all/current), readback
  - `system.virtual_desktop_alttab` — VirtualDesktopAltTabFilter (all/current), readback
  - `apps.default_terminal` — Console/%Startup DelegationConsole/DelegationTerminal GUIDs, readback
- History: PreviousValue restore for all new Native items.
- Placement: Power & Battery; Mouse; Colors; Background; Notifications; Multitasking; Advanced app settings.
- Skipped this round (honesty): time zone / DST (Admin + incomplete TZ list UX); Start recently added apps (unstable user/policy key); country/region GeoID beyond existing LocaleName (time.region_uri); touchpad taps/scroll (already devices.touchpad_uri); Explorer preview pane.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (taskbar multi-monitor/show-desktop + explorer checkboxes + mouse/cursor + snap natives, 2026-12-25 Asia/Shanghai)

- **Catalog +9 Native** (total **252**): Native **164** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `personalization.taskbar_show_desktop` — TaskbarSd + TraySettings broadcast, readback
  - `personalization.taskbar_all_displays` — MMTaskbarEnabled, readback
  - `personalization.taskbar_multi_monitor_mode` — MMTaskbarMode 0/1/2 (all / main+open / open-only), readback
  - `personalization.explorer_item_checkboxes` — AutoCheckSelect, readback (preview pane skipped: not a stable global setting)
  - `devices.mouse_double_click_speed` — DoubleClickSpeed + SPI_SETDOUBLECLICKTIME, readback
  - `devices.cursor_blink_rate` — CursorBlinkRate + SPI_SETCARETBLINKTIME (none/slow/medium/fast), readback
  - `system.snap_suggest` — SnapAssist, readback
  - `system.snap_layouts_drag_top` — EnableSnapBar, readback
  - `system.snap_joint_resize` — JointResize, readback
- History: PreviousValue restore for all new Native items.
- Placement: Taskbar behaviors under Personalization > Taskbar; File Explorer subcategory; Mouse/Keyboard under Bluetooth & devices; Snap under System > Multitasking.
- Skipped this round (honesty): Start recently added apps (policy/unstable user key); File Explorer preview pane (per-folder bags); time zone / DST (privilege + incomplete list UX). Lock screen toasts already covered by `system.notifications_settings`.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (taskbar autohide + desktop icons + badges/flashing, 2026-12-25 Asia/Shanghai)

- **Catalog +8 Native** (total **243**): Native **155** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `personalization.taskbar_autohide` — SHAppBarMessage ABM_GET/SETSTATE + StuckRects3 Settings[8] bit0, live readback
  - `personalization.taskbar_badges` — TaskbarBadges with readback
  - `personalization.taskbar_flashing` — TaskbarFlashing with readback
  - `personalization.desktop_icon_this_pc` / `user_files` / `network` / `recycle_bin` / `control_panel` — HideDesktopIcons NewStartPanel+ClassicStartMenu, SHChangeNotify, readback
- History: PreviousValue restore for all new Native toggles.
- Placement: Taskbar behaviors under Personalization > Taskbar; desktop icons under Personalization subcategory Desktop icon settings.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (keyboard rate + Storage Sense age days, 2026-12-25 Asia/Shanghai)

- **Catalog +3 Native** (total **235**): Native **147** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - devices.keyboard_repeat_rate — KeyboardSpeed + SPI_SETKEYBOARDSPEED (slow/medium/fast)
  - system.storage_sense_recycle_days — StoragePolicy 256 (1/14/30/60)
  - system.storage_sense_downloads_days — StoragePolicy 512 (never/1/14/30/60)
- History PreviousValue restore covered.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: portable-win/Rudderset.exe, WebView2Loader.dll, rudderset-server.exe, NSIS Rudderset-Setup-0.1.0.exe.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (Storage Sense schedule/cleanup + mouse/keyboard/Start/Explorer natives, 2026-12-25 Asia/Shanghai)

- **Catalog +8 Native** (total **232**): Native **144** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `system.storage_sense_schedule` — Storage Sense run frequency (`StoragePolicy\204`: during low disk / daily / weekly / monthly)
  - `system.storage_sense_temp_files` — delete unused temp files (`04`)
  - `system.storage_sense_recycle_bin` — empty old Recycle Bin files (`08`)
  - `system.storage_sense_downloads` — clean old Downloads files (`32`)
  - `devices.mouse_primary_button` — SwapMouseButtons + SPI_SETMOUSEBUTTONSWAP
  - `devices.keyboard_repeat_delay` — KeyboardDelay + SPI_SETKEYBOARDDELAY
  - `personalization.start_show_most_used` — Start_TrackProgs
  - `personalization.explorer_compact_mode` — UseCompactMode
- History: PreviousValue restore covered for the new Native toggles/selects.
- Honesty: Storage Sense items write policy only (no in-app immediate deletes). Existing transparency/taskbar/clipboard/nearby/camera/mic items were not duplicated.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **65 passed**; desktop vitest **13 passed**. Artifacts rebuilt: `portable-win/Rudderset.exe`, WebView2Loader.dll, rudderset-server.exe, NSIS `Rudderset-Setup-0.1.0.exe`.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (Win11 colors/multitasking/ARSO + changelog fix, 2026-12-25 Asia/Shanghai)

- **CHANGELOG fix**: restored newline after `## Unreleased` before Brightness honesty (was glued as `## Unreleased- Brightness…` at `43ae6d9`).
- **Catalog +6 Native** (total **224**): Native **136** / Managed **64** / ReadOnly **19** / Uri **3** / AppPreference **1** / Unsupported **1**.
  - `personalization.color_prevalence_start` — Start/任务栏强调色（Personalize ColorPrevalence：off / start_taskbar / taskbar_only）
  - `personalization.color_prevalence_titlebars` — 标题栏/边框强调色（DWM ColorPrevalence）
  - `system.shake_minimize` — 摇动标题栏最小化（DisallowShaking 取反）
  - `system.snap_layouts_flyout` — 悬停最大化显示贴靠布局（EnableSnapAssistFlyout）
  - `system.rotation_lock` — 旋转锁定（AutoRotation Enable 取反，Admin）
  - `accounts.signin_info_restart` — 更新/重启后用登录信息自动完成设置（DisableAutomaticRestartSignOn 机器策略，Admin）
- **Honesty**: accent color write no longer forces DWM ColorPrevalence=1; title-bar accent is a separate toggle. Fixed ColorizationColor registry path escaping.
- **History**: new Native items use PreviousValue restore; added tests for explorer_launch_to Select and new toggles/select.
- Focus assist / focus sessions / Xbox networking remain honest **URI** (no verified R/W/readback).
- Tests: cargo test --workspace --offline **64 passed**; desktop vitest **13 passed**.
- Artifacts rebuilt under portable-win/.
- Never resets this PC. Not pushed. Not run on real Windows.

## Unreleased — local upgrade (Win11 IA fill + honesty, 2026-12-25 Asia/Shanghai)

- **Catalog +6 Native** (total **218**): Native **130** / Managed 64 / ReadOnly 19 / Uri **3** / AppPreference 1 / Unsupported 1.
  - `personalization.explorer_launch_to` — File Explorer `LaunchTo` (Home / This PC / OneDrive)
  - `personalization.touch_keyboard_auto` — TabletTip `EnableDesktopModeAutoInvocation` (个性化 → 触摸键盘)
  - `privacy.search_web_results` — `BingSearchEnabled`
  - `privacy.search_cloud_msa` / `privacy.search_cloud_aad` — SearchSettings cloud content toggles
  - `update.restart_notifications` — `RestartNotificationsAllowed2`
- **Honesty**: `update.advanced_options_uri` retitled to **尽快获取最新更新** (only `IsExpedited`); ON writes 1. No longer pretends to be the whole Advanced options page.
- **ReadOnly**: `system.about_info` probes hostname / ProductName / DisplayVersion / build / CPU / RAM / uptime (still ReadOnly).
- Focus assist / focus sessions / Xbox networking remain honest **URI**.
- Kept informational ReadOnly (Hello, passkeys, BitLocker, activation, Insider, family/work wizards, UserChoice, etc.) — no fake protected writes.
- Tests: `cargo test --workspace --offline` **62 passed**; desktop vitest **13 passed**.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, WebView2Loader.dll, rudderset-server.exe, NSIS `Rudderset-Setup-0.1.0.exe`.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (display arrangement + endpoint honesty)

- Display topology (`system.display_topology`): in-app **relative arrangement** (`place:left_of|right_of|above|below`), **orientation** (`orient:0|90|180|270`), absolute `move:`, and atomic `layout:` restore. Summary now includes `pos=x,y ori=deg`. Win32 path stages with `CDS_NORESET` then commit, with position/orientation/primary **readback**. Explicitly **not** a drag-canvas editor; primary stays at (0,0).
- History restore for display topology now re-applies the previous full layout via `layout:`.
- UI honesty: `ENDPOINT_IDS` now includes `system.display_topology`, `system.sound_volume_mixer`, `system.computer_name`, `apps.app_execution_aliases` so their Managed endpoint panels actually render (were implemented but unreachable).
- Focus assist / focus sessions / Xbox networking: still honest **URI** (no verified stable read/write/readback this round).
- Catalog still **212**: Native 124 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1 (feature depth inside Managed; no new catalog rows).
- Tests: `cargo test --workspace --offline` **62 passed**; desktop vitest **13 passed**; artifacts rebuilt under `portable-win/`.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC displays during development on this Linux box.

## Unreleased — local upgrade (per-app volume mixer + display primary + catalog docs)

- **Per-app volume mixer** (`system.sound_volume_mixer`): Managed in-app list/set via `IAudioSessionManager2` + `IAudioSessionControl2` + `ISimpleAudioVolume` (`volume:<pid>:<0-100>`, `mute:<pid>:<0|1>`) with readback and history restore. Placed under System > Sound. System page is metadata/fallback only.
- **Connected displays & primary** (`system.display_topology`): Managed in-app enumeration with primary `*` marker; `primary:<device>` uses `ChangeDisplaySettingsExW(CDS_SET_PRIMARY)` + readback. Explicitly **not** a full drag-layout editor. Resolution/refresh/HDR remain on `system.display_uri` (Native).
- Docs: `docs/WINDOWS_SETTINGS_CATALOG.md` refreshed to match current catalog (stale URI claims for resolution/HDR/Bluetooth/Wi-Fi and Storage Spaces “Planned” corrected; historical pass-2 notes retained and marked outdated).
- Catalog notes: `system.display_scale` / `system.display_uri` / `system.sound_uri` descriptions no longer claim “open system page” as the primary behavior.
- Catalog **212**: Native 124 / Managed **64** / ReadOnly 19 / Uri **3** / AppPreference 1 / Unsupported 1.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline **56 passed**; desktop vitest **13 passed** (mixer/topology parsers + history restore).
- Artifacts rebuilt: `portable-win/Rudderset.exe`, WebView2Loader.dll, rudderset-server.exe, NSIS `Rudderset-Setup-0.1.0.exe`.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.


## Unreleased — local upgrade (sound advanced + IA audit + lighter UI refresh)

- **Sound advanced expansion** (`system.sound_endpoints`): in-app **communications default** out/in via `IPolicyConfig::SetDefaultEndpoint(eCommunications)`; **exclusive allow / exclusive priority** via endpoint Fx property keys with readback; **disable SysFx enhancements** via `PKEY_AudioEndpoint_Disable_SysFx` with readback; **spatial sound** `off` / `windows_sonic` write+readback (vendor GUID formats stay read-only display). Ducking remains on `system.sound_advanced`.
- History restore covers comms defaults, exclusive_*, disable_sysex, spatial(off/windows_sonic).
- UI: sound endpoint panel sections for communications defaults + advanced properties; confirmation refresh now updates overview/history and **only touched settings** (avoids re-reading all catalog values). Favorite toggle is local-only.
- **IA audit (Win11 Settings map)**: catalog still **210**. No silent URI relabel. Still honest URI: focus assist, focus sessions, Xbox networking (no verified R/W/readback). Still not full originals: per-app volume mixer (IAudioSessionManager2), vendor spatial packs beyond Sonic, BitLocker changes, complex Bluetooth pairing UI, recovery reset (never), optional-updates system page open (WUA install remains in-app), cleanmgr/srchadmin/fonts-folder/user-profiles **labeled fallbacks only**.
- ReadOnly review: activation, Hello/passkeys, BitLocker status, Defender status, Insider, data-usage limits, linked devices, family/work accounts kept ReadOnly (no verified safe writer).
- Catalog notes/aliases updated for sound items. Bridge: `GET /api/settings/{id}` for targeted refresh.
- Tests: cargo test --workspace --offline **51 passed**; desktop vitest **10 passed**. Artifacts rebuilt: `portable-win/Rudderset.exe`, WebView2Loader.dll, rudderset-server.exe, NSIS `Rudderset-Setup-0.1.0.exe`.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (ISearchCrawlScopeManager + disk cleanup scan + fonts install)

- Search Windows: **authoritative** crawl-scope writes via `ISearchCrawlScopeManager` (`AddUserScopeRule` + `SaveAll`) with `IncludedInCrawlScope` readback. Listing prefers `EnumerateScopeRules`; if the COM enumerator cannot be walked, read-only WorkingSetRules is labeled as the CSM persistence mirror (never the write path). Registry-only Include writes removed. `open`/srchadmin remains fallback only.
- Disk Cleanup: in-app `VolumeCaches` category scan/list (no Purge / no silent deletes). `open` launches interactive cleanmgr as labeled fallback. In-app purge commands are refused.
- Fonts: `install:<path>` with UI confirmation + history; `confirm_uninstall:<name>` requires typed name + confirmation and blocks common system fonts. Development must not delete fonts. Folder open remains fallback.
- UI: search/cleanmgr/fonts endpoint panels updated; cleanmgr default action is `scan`.
- Catalog **210**: Native 124 / Managed 62 / ReadOnly 19 / Uri **3** / AppPreference 1 / Unsupported 1 (unchanged counts; honesty upgrades inside Managed).
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Tests: cargo test --workspace --offline; desktop vitest; artifacts rebuilt under `portable-win/` when source changed.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (public folder/password sharing + search index + NIC bindings)

- Advanced sharing: in-app **public folder sharing** via 'ISharingConfigurationManager' (DEFSHAREID_PUBLIC) with ShareExists/GetSharePermissions readback; **password-protected sharing** via LSA 'EveryoneIncludesAnonymous' + LanmanServer 'RestrictNullSessAccess' with readback. History restores all four toggles. 'open' remains labeled legacy fallback only.
- Search Windows: Managed in-app WorkingSetRules include/exclude listing + 'exclude:'/'include:' writeback (restart WSearch) + best-effort rebuild; 'open'/srchadmin labeled fallback for file-type UI.
- Adapter advanced: Managed 'Get/Enable/Disable-NetAdapterBinding' for ms_tcpip/ms_tcpip6 and common bindings, plus global IPv6 DisabledComponents; UI endpoint panel.
- Focus assist / focus sessions / Xbox networking: still URI (no verified stable read/write/readback path this round).
- Catalog **210**: Native 124 / Managed 62 / ReadOnly 19 / Uri **3** / AppPreference 1 / Unsupported 1 (unchanged counts; honesty upgrades inside Managed).
- UI: advanced sharing / search index / adapter binding endpoint panels; primary actions stay in-app.
- Tests: cargo test --workspace --offline 48 passed; desktop vitest 10 passed; history restore coverage for publicfolder/password/bind/exclude.
- Artifacts rebuilt under 'portable-win/' when source changed.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (mobile hotspot WinRT + advanced sharing)

- Mobile hotspot: `network.mobile_hotspot_uri` removed; new Managed `network.mobile_hotspot` uses WinRT `NetworkOperatorTetheringManager` Start/StopTetheringAsync with `TetheringOperationalState` readback (SSID/client summary). Capability failures refuse fake registry success. System page remains metadata only.
- Advanced sharing: `network.advanced_sharing` now toggles Network Discovery + File/Printer Sharing in-app via language-independent firewall groups (`@FirewallAPI.dll,-32752/-28502`) with Enabled readback; `open` is labeled legacy UI fallback for public-folder/password options. History can restore discovery/fileshare.
- UI: advanced sharing endpoint panel (on/off buttons + legacy open). Frontend build + vitest 10 passed.
- Catalog **210**: Native 124 / Managed 62 / ReadOnly 19 / Uri **3** / AppPreference 1 / Unsupported 1.
- Remaining honest URI: focus assist, focus sessions, Xbox networking.
- Remaining managed/system fallback launches (not counted as full in-app settings): recovery reset → ms-settings:recovery (never resets in-app); cleanmgr interactive; search indexing UI; fonts folder open; user profiles sysdm dialog; optional updates `open`; bluetooth complex-pair system page; advanced sharing `open` legacy UI.
- Tests: `cargo test --workspace --offline` (incl. tethering + advanced_sharing restore); Windows cross-check of WinRT module OK.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, WebView2Loader.dll, rudderset-server.exe, NSIS `Rudderset-Setup-0.1.0.exe`.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (fonts list + taskbar + honesty)

- Fonts: `personalization.fonts_installed` is now an **in-app list of registry font names** (machine+user, filterable UI). `open` / Fonts folder is explicitly labeled **fallback only** — not counted as font management itself. `personalization.fonts_folder` note matches.
- User profiles: in-app ProfileList listing improved (more rows, clearer SID/path). System dialog remains **fallback only**; still **never deletes** profiles in-app.
- Honesty: `network.mobile_hotspot_uri` demoted Native → **URI** (ICS/WinRT not implemented; no fake registry toggle).
- New Native: `personalization.taskbar_end_task`, `personalization.taskbar_combine` (TaskbarGlomLevel), `system.print_screen_snipping`.
- UI nav review: sidebar categories already match Win11 order (系统→蓝牙和设备→网络→个性化→应用→账户→时间语言→游戏→辅助功能→隐私→Windows Update).
- Catalog **210**: Native 124 / Managed 61 / ReadOnly 19 / Uri 4 / AppPreference 1 / Unsupported 1.
- Tests: `cargo test --workspace --offline` 39 passed; desktop vitest 10 passed.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, WebView2Loader.dll, rudderset-server.exe, NSIS `Rudderset-Setup-0.1.0.exe`.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC.

## Unreleased — local upgrade (not pushed)

- Accessibility keyboard page: Managed SPI toggles for Sticky/Filter/Toggle Keys (SystemParametersInfo set + get verify); UI panel with three live toggles; history restore reapplies previous flag. Individual Native toggles also use SPI.
- Advanced system (suggestion #13): `system.startup_recovery_dump` (CrashDumpEnabled Native select), `system.user_profiles` (ProfileList + open sysdm dialog; never deletes profiles in-app).
- Fonts: `personalization.fonts_installed` Managed count + open Fonts folder (alongside existing ClearType / folder open).
- Catalog now **207**: Native 122 / Managed 61 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, WebView2Loader.dll, rudderset-server.exe, NSIS `Rudderset-Setup-0.1.0.exe`.
- Tests: `cargo test --workspace --offline` 38 passed.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC disks.

## Unreleased — local upgrade (2026-12-25 night, AppPreference + gaps)

- Honesty: added `ImplementationStatus::AppPreference`. `accounts.local_account_path` is **APP_PREFERENCE** (writes `HKCU\\Software\\Rudderset\\LocalAccountEmphasis` only), not Native Windows. UI badge「APP 应用偏好」; Native Windows counts exclude it.
- Focus assist / focus sessions: researched CloudStore `quiethourssettings` + WNF read path and FocusSessionManager (limited WinRT). No parseable write+readback fixtures like night light → remain honest URI (3).
- New Managed: `system.machine_environment_variables` (HKLM Session Manager Environment, admin, verify readback).
- Accessibility keyboard page: live Sticky/Filter/Toggle Flags summary (still ReadOnly; toggles stay Native items).
- History empty-state copy clarified; search filter includes APP_PREFERENCE.
- Catalog **204**: Native Windows 121 / AppPreference 1 / Managed 58 / ReadOnly 20 / Uri 3 / Unsupported 1.
- Artifacts rebuilt: `portable-win/Rudderset.exe`, WebView2Loader.dll, rudderset-server.exe, NSIS `Rudderset-Setup-0.1.0.exe`.
- Tests: `cargo test --workspace --offline` 36 passed; desktop vitest 10 passed.
- Not pushed. Not run on real Windows. Never touches SystemSettings.exe / user PC disks.

## Unreleased — local upgrade (2026-12-25 late evening, honesty + gaps)

- Honesty: `accounts.local_account_path` is now Native Rudderset UI preference (`HKCU\Software\Rudderset\LocalAccountEmphasis`), not a Windows account-policy Managed claim. Title/notes say 界面偏好; select returns mode only; 「你的信息」panel uses the preference and refuses to present it as MSA policy.
- Night light: CloudStore Bond state blob on/off with registry readback verify (fixtures + unit tests). Promoted Uri → Native toggle. Schedule/temperature still use system page.
- Airplane mode: IRadioManager COM Get/SetSystemRadioState with verify (no fake registry-only success).
- Catalog **203**: Native 122 / Managed 57 / ReadOnly 20 / Uri 3 / Unsupported 1. Remaining URI: focus assist, focus sessions, Xbox networking.