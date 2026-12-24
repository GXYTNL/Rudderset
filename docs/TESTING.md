# 测试与验证记录 (TESTING)

- **Rust 工作区测试**：`cargo test --workspace`（覆盖目录唯一性与诚实状态、Schema 范围与只读拦截、SHA-256 快照与防篡改、离线拼音/模糊/意图搜索、CRITICAL 二次确认拦截、故障自动回滚验证、端到端快照恢复）。
- **前端测试与构建**：`pnpm --dir apps/desktop build`（`tsc --noEmit && vite build`）与 `pnpm --dir apps/desktop test`（Vitest）。
- **Windows 11 CI**：`.github/workflows/ci.yml` 在 `windows-latest` 上执行原生 Rust 编译测试与 Tauri 2 安装包构建。
