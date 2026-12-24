# ARCHITECTURE.md — New Settings 系统架构

## 分层架构

```
+---------------------------------------------------------------+
|  apps/desktop (React 19 + TypeScript + Vite + Fluent 2 UI)    |
|  - Tauri IPC (@tauri-apps/api) / Local HTTP Bridge Adapter    |
+-------------------------------+-------------------------------+
                                | Whitelisted Typed Commands Only
+-------------------------------v-------------------------------+
|  src-tauri (Tauri 2 Host)  /  new-settings-server (Dev Bridge)|
+-------------------------------+-------------------------------+
                                |
+-------------------------------v-------------------------------+
|  crates/app-core (State Coordinator, Mode, Favorites, Flow)   |
+------+-------------+----------------+---------------+---------+
       |             |                |               |
       v             v                v               v
  search-engine  operation-engine  config-versioning  audit-log
       |             |                |
       v             v                v
  settings-catalog  windows-integration  config-schema
                     |           |
          #[cfg(windows)]   #[cfg(not(windows))]
          Win32/Registry    Transparent Sandbox
                     |           |
                     +-----+-----+
                           v
                     crates/domain
```

## 核心安全不变量
1. 前端禁止直接执行 Shell 命令或拼接 PowerShell 脚本，仅可向 Rust 后端提交结构化 Setting ID 与目标值。
2. 后端在 `OperationEngine` 内强制执行 `DISCOVER → VALIDATE → SNAPSHOT → PREVIEW → USER_CONFIRM → EXECUTE → VERIFY → COMMIT`。
3. `AppMode::Advanced` 仅控制高级条目的可见性，绝不自动提权或绕过确认。
