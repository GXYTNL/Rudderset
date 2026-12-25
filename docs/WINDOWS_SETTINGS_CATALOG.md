# Windows 11 设置目录说明 (WINDOWS_SETTINGS_CATALOG)

所有设置项由 `crates/settings-catalog` 统一定义。Rudderset 按 Windows 11 原生信息架构组织 11 大分类，并在对应分类下补充建议中的高级/控制面板能力。

## 实现状态（诚实标注）

- **NATIVE**：通过 Windows 注册表/Win32 API 原生读写并支持回读校验。
- **MANAGED**：通过受控管理流程操作（电源计划、DNS、UAC、Win+I 接管、自定义/永久暂停更新等）。
- **URI**：诚实标注为跳转 Windows 原生设置页（`ShellExecuteW` 打开 `ms-settings:`），**绝不伪装成应用内原生页**。
- **READ_ONLY**：仅安全读取状态。
- **UNSUPPORTED**：当前 OS/版本不适用。
- **PLANNED**：已纳入目录与正确分类位置，原生实现尚未完成（如完整磁盘管理、设备管理器树、网卡高级绑定、BitLocker 全套管理等）。

## 覆盖说明（务必诚实）

本仓库**尚未**做到「Windows 11 每一个设置开关都有完整原生实现」。当前目标是：

1. 分类与子分类位置符合 Win11 使用习惯；
2. 高频与建议清单中的高级项有明确入口；
3. 能原生做的标 NATIVE/MANAGED，不能的标 URI/PLANNED；
4. 每次变更写入独立操作历史，支持按项恢复。

运行时可通过 `SettingsCatalog::category_summaries()` 查看各状态计数。
