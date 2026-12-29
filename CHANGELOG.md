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