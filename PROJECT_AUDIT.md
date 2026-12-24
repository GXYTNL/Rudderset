# PROJECT_AUDIT.md — 仓库与构建审计记录

## 初始状态（2026-12-25）
- 仓库 `GXYTNL/New-Settings` 初始仅包含 `AGENTS.md`、`MASTER_DEVELOPMENT_PROMPT.md`、`README.md` 与 MIT/Apache-2.0 许可证，无任何源码。

## 当前实现状态（`feat/mvp-foundation` 分支）
- **Rust Cargo Workspace（9 个独立 Crate）**：
  - `crates/domain`：核心领域模型与错误类型
  - `crates/settings-catalog`：覆盖全部 11 大 Win11 分类 + 高级管理 + 一键替代集成中心（43 项诚实状态目录）
  - `crates/search-engine`：离线中文/英文/全拼/首字母/模糊/自然语言意图搜索引擎
  - `crates/config-schema`：类型与范围校验、Schema 兼容性检查
  - `crates/config-versioning`：JSON 文件持久化快照、SHA-256 防篡改校验、差异对比
  - `crates/audit-log`：JSONL 追加写入结构化审计日志
  - `crates/windows-integration`：平台抽象 `SystemProvider` + `#[cfg(windows)]` Win32/Registry 原生实现 + Linux/测试透明 Sandbox 实现
  - `crates/operation-engine`：强制安全工作流引擎、CRITICAL 二次确认拦截与自动回滚验证
  - `crates/app-core`：应用协调器 + 本地 HTTP/JSON 桥接服务 `new-settings-server`
- **Tauri 2 宿主（`src-tauri/`）**：白名单 IPC 命令、最小权限 `capabilities/default.json`、`tauri.conf.json`。
- **Fluent Design 2 前端（`apps/desktop/`）**：React 19 + TypeScript + Vite 6，支持 Tauri 2 IPC 与本地 Rust 桥接双模式。

## 诚实的验证边界
- **已在 Linux 实测通过**：全部 9 个 Rust Crate 编译与 `cargo test --workspace`、前端 `tsc --noEmit` + `vite build` + `vitest run`、真实 Rust 后端与前端端到端交互。
- **需 Windows 11 x64 环境验证**：`#[cfg(windows)]` Win32 注册表/ShellExecuteW 运行时测试、Tauri 2 NSIS/MSI 安装包打包（已配置 `.github/workflows/ci.yml` 的 `windows-latest` 作业）。
