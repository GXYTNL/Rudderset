# Windows 11 设置目录说明 (WINDOWS_SETTINGS_CATALOG)

所有设置项由 `crates/settings-catalog` 统一定义，当前覆盖全部 11 个 Windows 11 原生分类 + 高级管理 + 一键替代集成中心（共 43 项核心条目）：

- **NATIVE**：通过 Windows 注册表/Win32 API 原生读写并支持回读校验（如深浅色主题、透明效果、任务栏对齐/小组件/搜索框、经典右键菜单、文件扩展名、剪贴板历史、存储感知、鼠标速度/加速、系统代理、游戏模式、Game Bar、广告 ID、活动时间、传递优化、协议注册等）。
- **MANAGED**：通过受控管理流程操作（电源计划、DNS 策略、UAC 策略、一键接管 Win+I、快捷方式等）。
- **URI**：诚实标注为跳转 Windows 原生设置页（`ShellExecuteW` 打开 `ms-settings:`）。
- **READ_ONLY**：仅安全读取状态（系统硬件规格、Defender 防病毒状态）。
