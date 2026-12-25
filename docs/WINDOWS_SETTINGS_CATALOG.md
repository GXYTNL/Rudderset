# Windows 11 设置目录说明 (WINDOWS_SETTINGS_CATALOG)

所有设置项由 `crates/settings-catalog` 统一定义。Rudderset 按 Windows 11 原生信息架构组织 11 大分类，并在对应分类下补充高级与控制面板能力。

## 实现状态（诚实标注）

- **NATIVE**：通过 Windows 注册表 / Win32 API 原生读写并支持回读校验与 `PreviousValue` 历史恢复。
- **MANAGED**：通过受控管理流程操作（电源计划、DNS、UAC、Win+I 接管、自定义/永久暂停更新、音频会话混音、显示主屏与拓扑等）。
- **URI**：诚实标注为跳转 Windows 原生设置页（`ShellExecuteW` 打开 `ms-settings:`），**绝不伪装成应用内原生页**。当前仅保留 3 项：`system.focus_assist`、`system.focus_session_duration`、`gaming.xbox_networking`。
- **READ_ONLY**：仅安全读取状态（例如系统规格摘要、更新历史、网络诊断等）。
- **APP_PREFERENCE**：仅影响 Rudderset 自身界面偏好，不是 Windows 系统策略（1 项）。
- **UNSUPPORTED**：当前 OS/版本不适用（1 项）。
- **PLANNED**：0 项。

## 当前计数（与 `crates/settings-catalog/src/lib.rs` 同步）

- 目录总数：**400**
  - **Native**：**312**
  - **Managed**：**64**
  - **ReadOnly**：**19**
  - **Uri**：**3**
  - **AppPreference**：**1**
  - **Unsupported**：**1**

运行 `SettingsCatalog::category_summaries()` 或查看最新 `CHANGELOG.md` 可核对逐批明细。

## 近期重点升级摘要

- **代理 PAC / 资源管理器 / 无障碍快捷键与托盘图标 / RDP NLA**：代理自动配置脚本地址（`AutoConfigURL`）、资源管理器状态栏（`ShowStatusBar`）与列表键入行为（`TypeAhead`）、高对比度快捷键（`HCF_HOTKEYACTIVE`）、鼠标键快捷键与托盘图标（`MKF_HOTKEYACTIVE`/`MKF_INDICATOR`）、粘滞键托盘图标（`SKF_INDICATOR`）、远程桌面 NLA（`RDP-Tcp\UserAuthentication`）。
- **电源按钮 / 区域长格式 / 粘滞键与鼠标键 / 桌面图标**：电源按钮与睡眠按钮动作（AC/DC `powercfg SUB_BUTTONS PBUTTONACTION/SBUTTONACTION`）、长时间/长日期格式（`sTimeFormat`/`sLongDate`）、粘滞键双击锁定与两键关闭（`SKF_TRISTATE`/`SKF_TWOKEYSOFF`）、鼠标键 Ctrl/Shift 变速与 NumLock 模式（`MKF_MODIFIERS`/`MKF_REPLACENUMBERS`）、显示桌面图标（`HideIcons`）。
- **桌面端 UX**：紧凑桌面密度模式（`.density-compact` 持久化）、常规分类并排对照双栏视图、操作历史状态筛选与恢复清晰度、`useMemo` 分类分组优化。
- **Windows 更新**：持续创新抢先获取（`IsContinuousInnovationOptedIn`）、按流量计费网络下载更新（`AllowAutoWindowsUpdateDownloadOverMeteredNetwork`）、重启通知（`RestartNotificationsAllowed2`）、`IsExpedited`。
- **游戏截图（GameDVR）**：帧率（30/60 fps）、视频质量（标准/高）、捕获鼠标光标、最大录制时长（`MaximumRecordLength` `REG_QWORD` 100ns）。
- **辅助功能**：Sound Sentry 视觉通知、通知显示时长（`MessageDuration`）、文本光标粗细与指示器大小、放大镜反转颜色与平滑边缘、讲述人自启/快捷键/详细程度（`UserVerbosityLevel`）、实时字幕音频源与脏话过滤、字幕样式。
- **区域格式 / 打印机 / 远程协助 / 代理**：一周的第一天（`iFirstDayOfWeek`）、短时间/短日期格式（`sShortTime` / `sShortDate`）、度量衡系统（`iMeasure`）、让 Windows 管理默认打印机（`LegacyDefaultPrinterMode`）、放大镜缩放增量（`ZoomIncrement`）、远程协助（`fAllowToGetHelp`）、本地地址跳过代理（`ProxyOverride` `<local>`）。
- **输入 / 鼠标 / 隐私**：鼠标水平滚动与自动吸附默认按钮（`SPI_SETSNAPTODEFBUTTON`）、多语言文本建议、选词后自动空格、任务栏触控键盘图标、应用启动跟踪（`Start_TrackProgs`）、网站语言列表访问（`HttpAcceptLanguageOptOut`）、搜索亮点与剪贴板建议操作。

## 诚实原则

- 绝不将外部跳转、应用偏好或未验证路径伪装为 Native。
- 重置此电脑（`system.recovery_reset`）永远不会执行真实重置。
- 所有写入均经过安全确认计划与审计日志，且不替换 `SystemSettings.exe`。
