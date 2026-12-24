# SECURITY.md — 安全模型与风险边界

## 安全原则
1. **最小权限（Least Privilege）**：默认 `asInvoker` 普通用户权限启动，仅当修改 `HKLM` 或系统策略时才提示需要管理员权限。
2. **禁止隐式提权**：开启「高级模式」绝不会自动提权或跳过确认。
3. **CRITICAL 强制二次确认**：所有 `CRITICAL` 级操作要求输入 `CONFIRM CRITICAL` 精确短语，拒绝静默执行。
4. **绝不破坏受保护系统文件**：一键替代 Win11 设置绝不修改、删除或劫持 `SystemSettings.exe`，亦不提供关闭 Microsoft Defender 或彻底关闭 UAC 的选项。
5. **写入前备份 + 写入后回读验证 + 失败自动回滚**：所有写操作均写入不可篡改的 JSONL 审计日志。
