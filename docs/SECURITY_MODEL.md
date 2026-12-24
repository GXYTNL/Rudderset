# 安全模型详解 (SECURITY_MODEL)

详见 `crates/operation-engine`：
- **状态机**：`DISCOVER → VALIDATE → SNAPSHOT → PREVIEW → USER_CONFIRM → EXECUTE → VERIFY → COMMIT`
- **失败保护**：任何写入或回读不一致均自动执行逆序 `ROLLBACK → VERIFY_ROLLBACK → REPORT_ERROR`。
- **风险分级**：
  - `LOW`：标准预览确认
  - `MEDIUM`：预览确认 + 自动快照
  - `HIGH`：风险警告 + 确认 + 强制快照 + 管理员权限提示
  - `CRITICAL`：强制快照 + 必须输入 `CONFIRM CRITICAL` 二次确认短语
