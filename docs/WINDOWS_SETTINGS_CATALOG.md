# Windows 11 设置目录说明 (WINDOWS_SETTINGS_CATALOG)

所有设置项由 `crates/settings-catalog` 统一定义。Rudderset 按 Windows 11 原生信息架构组织 11 大分类，并在对应分类下补充建议中的高级/控制面板能力。

## 实现状态（诚实标注）

- **NATIVE**：通过 Windows 注册表/Win32 API 原生读写并支持回读校验。
- **MANAGED**：通过受控管理流程操作（电源计划、DNS、UAC、Win+I 接管、自定义/永久暂停更新、音频会话混音、显示主屏切换等）。
- **URI**：诚实标注为跳转 Windows 原生设置页（`ShellExecuteW` 打开 `ms-settings:`），**绝不伪装成应用内原生页**。
- **READ_ONLY**：仅安全读取状态。
- **APP_PREFERENCE**：仅影响 Rudderset 自身界面偏好，不是 Windows 系统策略。
- **UNSUPPORTED**：当前 OS/版本不适用。
- **PLANNED**：已纳入目录与正确分类位置，原生实现尚未完成。

## 当前计数（以代码目录为准；本轮约 **333**）

运行 `SettingsCatalog::category_summaries()` 或查看最新 CHANGELOG。本轮在既有目录上新增：

- `system.sound_volume_mixer`（Managed）：按应用音量混合器
- `system.display_topology`（Managed）：已连接显示器列表 + 设主屏 + 相对位置/方向（非拖拽画布编辑器）
- `personalization.explorer_launch_to`（Native）：资源管理器打开位置 LaunchTo
- `personalization.touch_keyboard_auto`（Native）：触摸键盘桌面自动显示
- `privacy.search_web_results` / `privacy.search_cloud_msa` / `privacy.search_cloud_aad`（Native）：搜索网页结果与云内容
- `update.restart_notifications`（Native）：更新重启通知
- `update.advanced_options_uri` 诚实改名为「尽快获取最新更新」（仅 IsExpedited）
- `personalization.color_prevalence_start` / `color_prevalence_titlebars`（Native）：开始/任务栏与标题栏强调色
- `system.shake_minimize` / `system.snap_layouts_flyout`（Native）：多任务摇动标题栏与贴靠布局浮出
- `system.rotation_lock`（Native，Admin）：旋转锁定
- `accounts.signin_info_restart`（Native，Admin）：更新/重启后登录信息自动完成（机器策略）
- `system.about_info` 只读探测改为真实规格摘要

本轮新增 Native：Auto HDR / 窗口化游戏优化 / VRR、颜色滤镜类型与快捷键、放大镜缩放与跟随、讲述人语速音高音量、实时字幕音频源、笔菜单应用建议。
本轮新增 Native：tips/setup suggestions、静默建议应用、任务栏聊天、筛选键/粘滞键/切换键细项、鼠标键速度、鼠标指针方案；修正 time.typing_uri 为文本建议语义。
本轮新增 Native：电池屏熄/睡眠超时、Explorer 驱动器号/文件夹大小提示/导航展开/隐藏受保护 OS 文件、触摸板轻击与反向滚动；时区改为下拉；auto_dst 去掉 HKLM 回退。

本轮新增 Native：Explorer 文件夹选项 10 项（ShowRecent/ShowFrequent/ShowCloudFilesInQuickAccess/SeparateProcess/PersistBrowsers/IconsOnly/ShowTypeOverlay/HideDrivesWithNoMedia/SharingWizardOn/ShowSyncProviderNotifications）、accessibility.underline_shortcuts、time.time_zone、time.auto_dst。

本轮新增 Native：system.battery_percentage、devices.mouse_pointer_trails / mouse_hide_while_typing / mouse_pointer_sonar、personalization.auto_accent_color、personalization.wallpaper_fit、system.notifications_sound、system.virtual_desktop_taskbar / virtual_desktop_alttab、apps.default_terminal。

URI 仍仅为：**专注助手**、**专注时段**、**Xbox 网络**。

## IA 审计纪要

对照 Windows 11 设置信息架构后的诚实结论：

| 结论 | 说明 |
|------|------|
| 已覆盖主分类 | 系统 / 蓝牙和设备 / 网络和 Internet / 个性化 / 应用 / 账户 / 时间和语言 / 游戏 / 辅助功能 / 隐私和安全性 / Windows 更新 + 高级管理/集成 |
| 声音 | 主音量 Native；通信闪避 Managed；默认/通信端点、独占、增强禁用、空间 off/Sonic 在 `system.sound_endpoints`；**按应用混音**在 `system.sound_volume_mixer`（IAudioSessionManager2） |
| 显示 | 分辨率/刷新率/HDR 探测为 Native（`system.display_uri`）；缩放 Native；夜间模式 Native；**已连接显示器 + 设主屏 + 相对位置/方向** Managed（`system.display_topology`，含回读）；投影模式 Managed（DisplaySwitch）；**不是**系统那种拖拽画布布局编辑器 |
| 仍为 URI | 专注助手、专注时段、Xbox 网络（无稳定可回读写入路径） |
| 明显未完整原生 | 厂商空间音效包（Dolby 等）只读、BitLocker 变更、复杂蓝牙配对向导、重置此电脑（永久拒绝）、完整显示布局拖拽 |
| 标签后备（非 Native） | cleanmgr 交互打开、srchadmin、字体文件夹、用户配置文件对话框、可选更新系统页打开 |

## 覆盖说明（务必诚实）

本仓库**尚未**做到「Windows 11 每一个设置开关都有完整原生实现」。当前目标是：

1. 分类与子分类位置符合 Win11 使用习惯；
2. 高频与建议清单中的高级项有明确入口；
3. 能原生做的标 NATIVE/MANAGED，不能的标 URI/READ_ONLY，**绝不把跳转/打开文件夹/启动别的程序说成应用内设置**；
4. 每次变更写入独立操作历史，支持按项恢复。