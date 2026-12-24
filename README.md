# New Settings

> **Your Windows, Your Control.**

New Settings 是一个现代化、安全、透明、可恢复的 **Windows 11 系统设置与高级管理平台**，采用 **Tauri 2 + Rust (Cargo Workspace) + React + TypeScript + Vite** 架构构建。

## 核心特性

1. **完整重构 Windows 11 设置体验**：覆盖全部 11 大 Windows 11 设置分类（系统、蓝牙和设备、网络和 Internet、个性化、应用、账户、时间和语言、游戏、辅助功能、隐私和安全、Windows 更新），每一项均诚实标注实现状态（`NATIVE` / `MANAGED` / `URI` / `READ_ONLY` / `PLANNED`），绝不将 `ms-settings:` URI 跳转伪装成原生实现。
2. **一键替代 Win11 设置（安全可逆）**：绝不删除、覆写或破坏受 TrustedInstaller 保护的 `SystemSettings.exe`，通过可逆的 `Win+I` 快捷键接管、`new-settings://` 协议注册、托盘驻留与快捷方式集成实现一键替代，并支持一键还原默认 Windows 设置。
3. **离线全局智能设置搜索引擎（Ctrl+K）**：无需任何 AI API，毫秒级支持中文、英文、全拼、拼音首字母（如 `rwldq`、`yyssms`）、模糊拼写纠错（`clipbord`）与自然语言意图映射（如「屏幕太亮了想护眼」）。
4. **系统配置版本管理与 SHA-256 快照**：支持手动/操作前自动快照、SHA-256 完整性与防篡改校验、差异对比（Snapshot vs Current）以及单项/整份安全恢复计划。
5. **强制安全工作流与自动回滚**：所有写操作统一经 Rust 后端状态机 `DISCOVER → VALIDATE → SNAPSHOT → PREVIEW → USER_CONFIRM → EXECUTE → VERIFY → COMMIT` 执行；失败自动触发 `ROLLBACK → VERIFY_ROLLBACK`；`CRITICAL` 级操作强制输入 `CONFIRM CRITICAL` 二次确认。
6. **Fluent Design 2 现代界面**：支持深色/浅色 Mica 主题、5 种强调色切换、标准/高级双模式（高级模式绝不自动提权或跳过确认）。

## 快速开发与验证

### 1. Rust 核心工作区测试（跨平台）
```bash
cargo test --workspace
```

### 2. 前端类型检查、构建与单元测试
```bash
cd apps/desktop
pnpm install
pnpm build
pnpm test
```

### 3. Linux / 跨平台本地全栈预览（连接真实 Rust 后端）
```bash
# 终端 1：启动 Rust 本地 JSON 桥接服务（默认 127.0.0.1:14321，自动标注 Sandbox 模式）
cargo run --bin new-settings-server

# 终端 2：启动前端预览
cd apps/desktop && pnpm dev
```

### 4. Windows 11 x64 原生桌面安装包构建（Tauri 2）
在 Windows 11 x64 环境（或 GitHub Actions `windows-latest`）下执行：
```powershell
pnpm --dir apps/desktop install
cargo tauri build
```
产物包括 NSIS 安装包、MSI 安装包及便携可执行文件（依赖 Windows 11 内置 Microsoft Edge WebView2 Runtime）。

## 许可证

Dual-licensed under **MIT OR Apache-2.0**.
