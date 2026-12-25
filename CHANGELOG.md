# Changelog

## Unreleased

- Bluetooth: PnP adapter power on/off via SetupAPI/CfgMgr, list paired/connected devices; pairing still uses system page
- VPN: connect with optional username/password; create basic PPTP/L2TP/SSTP/IKEv2 entries via RasSetEntryPropertiesW
- Default apps: Managed read-only AssocQueryString summary; changes remain system-page only (UserChoice protected)
- Honest URI remainders reduced to 4 (Windows Hello, Family, Windows Backup, Voice Access)


## Unreleased — Rudderset upgrade

- Product identity renamed to **Rudderset** (user-facing). Dual license MIT OR Apache-2.0 unchanged.
- Expanded Windows 11 settings catalog to **128** items across all 11 native categories + advanced/integration, with honest NATIVE/MANAGED/URI/READ_ONLY/UNSUPPORTED/PLANNED labels.
- Added suggestion-driven advanced entries (NIC advanced, device manager, disk management, sound advanced, power lid/fast startup, Windows features, BitLocker, IP printer add, etc.) placed in Win11-expected categories.
- Added custom / indefinite Windows Update pause + resume (`update.pause_updates` / `update.pause_restore`).
- Added dedicated **operation history** with before/after values and per-item restore via safety workflow.
- Search results now include current value / source / restart hints; UI densified for desktop Fluent aesthetics.
- Protocol registration display updated toward `rudderset://` (reversible; does not touch SystemSettings.exe).

## [0.1.0] - 2026-12-25
### Added
- 完整的 9-Crate Rust Cargo Workspace（domain, settings-catalog, search-engine, config-schema, config-versioning, audit-log, windows-integration, operation-engine, app-core）。
- Tauri 2 桌面宿主（`src-tauri/`）与本地 Rust JSON 桥接服务（`new-settings-server`）。
- Fluent Design 2 风格 React 19 + TypeScript + Vite 前端，包含深/浅色 Mica 主题、5 种强调色、系统概览、一键替代 Win11 设置集成中心、11 大分类、高级管理、快照对比恢复、审计日志与 `Ctrl+K` 命令面板。
- GitHub Actions 跨平台 CI（Linux 测试 + Windows 11 x64 原生编译与 NSIS/MSI 打包）。
