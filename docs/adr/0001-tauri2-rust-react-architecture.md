# ADR-0001: 采用 Tauri 2 + Rust Cargo Workspace + React/TypeScript 架构

## 状态
已采纳（2026-12-25）

## 决策
- 核心业务逻辑、Windows 注册表/Win32 API 集成、搜索索引、快照校验、安全工作流与审计日志全部放在模块化 Rust Cargo Workspace 中。
- 桌面宿主使用 Tauri 2（WebView2），前端使用 React 19 + TypeScript + Vite 构建 Fluent Design 2 界面。
- 同时提供本地 HTTP/JSON 桥接服务（`new-settings-server`），便于在非 Windows 环境进行端到端功能与视觉验证。

## 权衡
- 相比 Electron 内存占用更低且 Rust 后端内存安全；Windows 11 已原生内置 WebView2 Runtime。
- 便携版仍依赖系统 WebView2 Runtime，不得在未经实测的情况下宣称零依赖单文件。
