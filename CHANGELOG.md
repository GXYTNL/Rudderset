# CHANGELOG.md

## [0.1.0] - 2026-12-25
### Added
- 完整的 9-Crate Rust Cargo Workspace（domain, settings-catalog, search-engine, config-schema, config-versioning, audit-log, windows-integration, operation-engine, app-core）。
- Tauri 2 桌面宿主（`src-tauri/`）与本地 Rust JSON 桥接服务（`new-settings-server`）。
- Fluent Design 2 风格 React 19 + TypeScript + Vite 前端，包含深/浅色 Mica 主题、5 种强调色、系统概览、一键替代 Win11 设置集成中心、11 大分类、高级管理、快照对比恢复、审计日志与 `Ctrl+K` 命令面板。
- GitHub Actions 跨平台 CI（Linux 测试 + Windows 11 x64 原生编译与 NSIS/MSI 打包）。
