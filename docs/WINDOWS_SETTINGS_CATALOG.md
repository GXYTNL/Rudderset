# Windows 11 设置目录说明 (WINDOWS_SETTINGS_CATALOG)

所有设置项由 `crates/settings-catalog` 统一定义。Rudderset 按 Windows 11 原生信息架构组织 11 大分类，并在对应分类下补充建议中的高级/控制面板能力。

## 实现状态（诚实标注）

- **NATIVE**：通过 Windows 注册表/Win32 API 原生读写并支持回读校验。
- **MANAGED**：通过受控管理流程操作（电源计划、DNS、UAC、Win+I 接管、自定义/永久暂停更新等）。
- **URI**：诚实标注为跳转 Windows 原生设置页（`ShellExecuteW` 打开 `ms-settings:`），**绝不伪装成应用内原生页**。
- **READ_ONLY**：仅安全读取状态。
- **UNSUPPORTED**：当前 OS/版本不适用。
- **PLANNED**：已纳入目录与正确分类位置，原生实现尚未完成（如完整磁盘管理、设备管理器树、网卡高级绑定、BitLocker 全套管理等）。


## IA 审计纪要（本轮）

对照 Windows 11 设置信息架构后的诚实结论：

| 结论 | 说明 |
|------|------|
| 已覆盖主分类 | 系统 / 蓝牙和设备 / 网络和 Internet / 个性化 / 应用 / 账户 / 时间和语言 / 游戏 / 辅助功能 / 隐私和安全性 / Windows 更新 + 高级管理/集成 |
| 声音高级 | 通信闪避、默认端点、**通信默认端点**、**独占允许/优先级**、**禁用增强**、**空间音效 off/Sonic** 在应用内；厂商空间格式只读 |
| 仍为 URI | 专注助手、专注时段、Xbox 网络（无稳定可回读写入路径） |
| 明显未完整原生 | 逐应用音量混合器、完整显示拓扑编辑、BitLocker 变更、复杂蓝牙配对向导、重置此电脑（永久拒绝） |
| 标签后备（非 Native） | cleanmgr 交互打开、srchadmin、字体文件夹、用户配置文件对话框、可选更新系统页打开 |


## 覆盖说明（务必诚实）

本仓库**尚未**做到「Windows 11 每一个设置开关都有完整原生实现」。当前目标是：

1. 分类与子分类位置符合 Win11 使用习惯；
2. 高频与建议清单中的高级项有明确入口；
3. 能原生做的标 NATIVE/MANAGED，不能的标 URI/PLANNED；
4. 每次变更写入独立操作历史，支持按项恢复。

运行时可通过 `SettingsCatalog::category_summaries()` 查看各状态计数。

## 本轮升级摘要（Rudderset upgrade pass 2）

已将一批高频/建议项从 URI/PLANNED 提升为应用内 NATIVE 或 MANAGED（含沙箱读写与操作历史）：

- 个性化：桌面壁纸路径、锁屏路径、强调色
- 系统：显示缩放、Alt+Tab、环境变量、视觉效果、蓝屏自动重启、通信音量闪避、磁盘预览门禁、系统还原点创建意图
- 设备：自动播放、设备管理器受控计划、按 IP 添加打印机意图
- 网络：网卡 IPv6 绑定偏好
- 隐私/辅助功能/时间：开发人员模式、高对比度、文本大小、自动设置时间；BitLocker 改为诚实只读状态

仍为 URI 的典型项（诚实保留）：分辨率/刷新率/HDR、完整声音设备拓扑、蓝牙配对 UI、Wi-Fi/VPN 连接向导、默认应用关联（UserChoice）、Windows Hello 登录选项等。这些依赖完整系统 UI / 受保护哈希 / 生物识别 API，本构建不伪装为原生页。

仍为 PLANNED：存储空间（Storage Spaces）完整管理。

磁盘分区/格式化：仅 list/preview；blocked_execute 与真实盘 format: 一律拒绝。
