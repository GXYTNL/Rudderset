# 配置版本管理设计 (CONFIG_VERSIONING)

由 `crates/config-schema` 与 `crates/config-versioning` 实现：
- 快照持久化为规范 JSON 文件，使用 `SHA-256` 计算校验和，读取与对比前自动验证完整性，检测磁盘篡改。
- 支持快照与当前状态的逐项 Diff，自动过滤不可恢复项，并生成标准的 `OperationPlan` 走安全工作流恢复。
- 边界声明：仅管理受控配置状态，不替代完整磁盘映像或 Windows System Restore。
