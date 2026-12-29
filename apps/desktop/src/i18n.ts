import type { AppLanguage } from "./uiPrefs";

export interface AppStrings {
  sidebar: {
    searchPlaceholder: string;
    overview: string;
    oneClickReplace: string;
    globalSearch: string;
    win11Categories: string;
    systemManagement: string;
    advancedManagement: string;
    snapshots: string;
    history: string;
    audit: string;
    appSection: string;
    appSettings: string;
    modeAdvanced: string;
    modeStandard: string;
    modeHint: string;
  };
  topbar: {
    envNative: string;
    envSandbox: string;
    densityCompact: string;
    densityStandard: string;
    themeLight: string;
    themeDark: string;
    initialSetup: string;
    splitEnter: string;
    splitExit: string;
  };
  views: {
    homeTitle: string;
    homeSub: string;
    searchTitle: string;
    searchSub: string;
    snapshotsTitle: string;
    snapshotsSub: string;
    historyTitle: string;
    historySub: string;
    auditTitle: string;
    auditSub: string;
    appSettingsTitle: string;
    appSettingsSub: string;
  };
  closeDialog: {
    title: string;
    subtitle: string;
    trayTitle: string;
    trayDesc: string;
    exitTitle: string;
    exitDesc: string;
    remember: string;
    cancel: string;
  };
  settings: {
    tabs: {
      all: string;
      general: string;
      appearance: string;
      language: string;
      about: string;
    };
    generalTitle: string;
    generalDesc: string;
    closeBehaviorLabel: string;
    closeBehaviorDesc: string;
    closeAsk: string;
    closeTray: string;
    closeExit: string;
    trayStatusLabel: string;
    trayStatusDesc: string;
    trayStatusBadge: string;
    previewCloseDialogBtn: string;
    wizardLabel: string;
    wizardDesc: string;
    wizardBtn: string;
    resetLabel: string;
    resetDesc: string;
    resetBtn: string;
    resetDoneToast: string;
    appearanceTitle: string;
    appearanceDesc: string;
    themeLabel: string;
    themeDesc: string;
    themeLight: string;
    themeDark: string;
    themeSystem: string;
    accentLabel: string;
    accentDesc: string;
    materialLabel: string;
    materialDesc: string;
    materialSoftGlass: string;
    materialFrosted: string;
    densityLabel: string;
    densityDesc: string;
    densityStandard: string;
    densityCompact: string;
    fontFamilyLabel: string;
    fontFamilyDesc: string;
    fontSystem: string;
    fontYahei: string;
    fontSans: string;
    fontMono: string;
    fontScaleLabel: string;
    fontScaleDesc: string;
    fontPreviewLabel: string;
    fontPreviewSample: string;
    languageTitle: string;
    languageDesc: string;
    languageLabel: string;
    languageNote: string;
    aboutTitle: string;
    aboutDesc: string;
    versionLabel: string;
    platformLabel: string;
    platformValue: string;
    licenseLabel: string;
    licenseValue: string;
    checkUpdateBtn: string;
    checkingUpdate: string;
    upToDate: string;
    currentVersionStatus: (local: string, remote: string, comparison: number) => string;
    updateAvailable: string;
    openReleasePage: string;
    updateErrorPrefix: string;
    repoLink: string;
    releasesLink: string;
  };
}

const ZH: AppStrings = {
  sidebar: {
    searchPlaceholder: "搜索设置、拼音、意图...",
    overview: "系统概览",
    oneClickReplace: "一键替代 Win11 设置",
    globalSearch: "全局智能搜索",
    win11Categories: "Windows 11 设置分类",
    systemManagement: "系统管理与恢复",
    advancedManagement: "高级系统管理",
    snapshots: "配置快照与恢复",
    history: "操作历史",
    audit: "安全审计日志",
    appSection: "应用",
    appSettings: "软件设置",
    modeAdvanced: "高级模式",
    modeStandard: "标准模式",
    modeHint: "不自动提权 · 保留确认",
  },
  topbar: {
    envNative: "Windows 11 原生后端",
    envSandbox: "Sandbox 仿真模式 (Linux)",
    densityCompact: "紧凑密度",
    densityStandard: "标准密度",
    themeLight: "浅色",
    themeDark: "深色",
    initialSetup: "初始化设置",
    splitEnter: "并排对照",
    splitExit: "退出并排",
  },
  views: {
    homeTitle: "系统概览",
    homeSub: "设备状态、快捷控制与一键替代总览",
    searchTitle: "全局智能搜索",
    searchSub: "离线中文、英文、拼音、首字母与自然语言意图检索",
    snapshotsTitle: "配置版本与快照",
    snapshotsSub: "SHA-256 校验、差异对比与一键安全恢复",
    historyTitle: "操作历史",
    historySub: "每项变更的前后值记录，支持一键恢复误操作",
    auditTitle: "安全审计日志",
    auditSub: "所有变更、确认、验证与回滚的不可篡改记录",
    appSettingsTitle: "软件设置",
    appSettingsSub: "Rudderset 自身偏好、窗口关闭行为、字体主题、语言与版本更新",
  },
  closeDialog: {
    title: "关闭主窗口时如何处理？",
    subtitle: "选择点击窗口右上角关闭按钮后的操作，后续可随时在「软件设置」中修改。",
    trayTitle: "最小化到系统托盘（后台运行）",
    trayDesc: "主窗口隐藏至桌面右下角系统托盘，点击托盘图标可随时快速唤出。",
    exitTitle: "彻底退出 Rudderset",
    exitDesc: "立即结束 Rudderset 应用进程，不再在后台常驻运行。",
    remember: "记住我的选择（可在软件设置中修改）",
    cancel: "取消",
  },
  settings: {
    tabs: {
      all: "全部设置",
      general: "常规与窗口",
      appearance: "外观与字体",
      language: "语言",
      about: "关于与更新",
    },
    generalTitle: "常规与窗口行为",
    generalDesc: "控制窗口关闭策略、系统托盘常驻与初始化向导",
    closeBehaviorLabel: "关闭主窗口行为",
    closeBehaviorDesc: "点击窗口右上角 × 按钮时的默认处理方式",
    closeAsk: "每次询问",
    closeTray: "最小化到托盘（后台运行）",
    closeExit: "彻底退出",
    trayStatusLabel: "系统托盘常驻",
    trayStatusDesc: "应用启动后即在 Windows 桌面右下角通知区域显示图标；左键单击可快速唤出主窗口，右键可打开菜单。",
    trayStatusBadge: "已随启动自动启用",
    previewCloseDialogBtn: "预览关闭确认弹窗",
    wizardLabel: "首次初始化向导",
    wizardDesc: "重新打开欢迎引导，一步配置主题、强调色、材质与工作模式",
    wizardBtn: "重新打开向导",
    resetLabel: "恢复默认应用偏好",
    resetDesc: "将主题、强调色、字体、缩放、语言及关闭行为重置为默认值（不影响 Windows 系统设置）",
    resetBtn: "恢复默认偏好",
    resetDoneToast: "已恢复 Rudderset 默认应用偏好",
    appearanceTitle: "外观与字体",
    appearanceDesc: "实时调整界面主题、强调色、材质风格、密度与排版字体",
    themeLabel: "主题模式",
    themeDesc: "切换浅色、深色或自动跟随 Windows 11 系统配色",
    themeLight: "浅色",
    themeDark: "深色",
    themeSystem: "跟随 Windows",
    accentLabel: "强调色",
    accentDesc: "默认跟随 Windows 主题强调色，也可固定为指定颜色",
    materialLabel: "材质风格",
    materialDesc: "在柔和渐变玻璃与清爽通透磨砂两种表面质感之间切换",
    materialSoftGlass: "柔光玻璃",
    materialFrosted: "轻透磨砂",
    densityLabel: "界面密度",
    densityDesc: "标准模式留白舒展，紧凑模式同屏展示更多设置项",
    densityStandard: "标准",
    densityCompact: "紧凑",
    fontFamilyLabel: "界面字体",
    fontFamilyDesc: "即时切换 Rudderset 界面使用的排版字体族",
    fontSystem: "系统默认",
    fontYahei: "微软雅黑",
    fontSans: "清晰无衬线",
    fontMono: "等宽字体",
    fontScaleLabel: "字体缩放",
    fontScaleDesc: "按比例缩放界面字号与控件，适配不同屏幕与阅读距离",
    fontPreviewLabel: "排版实时预览",
    fontPreviewSample: "Rudderset — Your Windows, Your Control. 清晰稳定的 Windows 11 设置管理体验 0123456789",
    languageTitle: "语言",
    languageDesc: "选择 Rudderset 应用界面的显示语言",
    languageLabel: "界面语言",
    languageNote: "说明：切换为 English 后，软件设置、关闭弹窗、侧栏主要入口与顶栏按钮将切换为英文；部分 Windows 11 设置目录条目文案目前仍以简体中文为主。",
    aboutTitle: "关于与更新",
    aboutDesc: "应用版本信息、在线检查 GitHub 最新版本与开源仓库链接",
    versionLabel: "当前版本",
    platformLabel: "构建平台",
    platformValue: "Windows 11 x64 · Tauri 2 + Rust + React",
    licenseLabel: "开源许可证",
    licenseValue: "MIT OR Apache-2.0",
    checkUpdateBtn: "检查更新",
    checkingUpdate: "正在检查 GitHub 最新版本...",
    upToDate: "当前已是最新版本",
    currentVersionStatus: (local: string, remote: string, comparison: number) =>
      comparison > 0
        ? "当前为较新版本（" + local + "，GitHub 最新发布为 " + remote + "）"
        : "当前已是最新版本（" + local + "）",
    updateAvailable: "发现新版本",
    openReleasePage: "前往发布页下载",
    updateErrorPrefix: "检查更新失败：",
    repoLink: "GitHub 仓库",
    releasesLink: "Releases 发布页",
  },
};

const EN: AppStrings = {
  sidebar: {
    searchPlaceholder: "Search settings, pinyin, intent...",
    overview: "System Overview",
    oneClickReplace: "One-Click Replace Win11",
    globalSearch: "Global Smart Search",
    win11Categories: "Windows 11 Categories",
    systemManagement: "Management & Recovery",
    advancedManagement: "Advanced Management",
    snapshots: "Snapshots & Restore",
    history: "Operation History",
    audit: "Security Audit Log",
    appSection: "Application",
    appSettings: "App Settings",
    modeAdvanced: "Advanced Mode",
    modeStandard: "Standard Mode",
    modeHint: "No auto-elevation · Confirm first",
  },
  topbar: {
    envNative: "Windows 11 Native Backend",
    envSandbox: "Sandbox Simulation (Linux)",
    densityCompact: "Compact",
    densityStandard: "Standard",
    themeLight: "Light",
    themeDark: "Dark",
    initialSetup: "Setup Wizard",
    splitEnter: "Split View",
    splitExit: "Exit Split",
  },
  views: {
    homeTitle: "System Overview",
    homeSub: "Device telemetry, quick toggles and integration summary",
    searchTitle: "Global Smart Search",
    searchSub: "Offline Chinese, English, Pinyin and natural-language search",
    snapshotsTitle: "Snapshots & Restore",
    snapshotsSub: "SHA-256 verified baselines, diffs and one-click recovery",
    historyTitle: "Operation History",
    historySub: "Before/after values for every change with one-click rollback",
    auditTitle: "Security Audit Log",
    auditSub: "Immutable trail of every confirmation, write, verify and rollback",
    appSettingsTitle: "App Settings",
    appSettingsSub: "Rudderset preferences, close behavior, appearance, fonts, language & updates",
  },
  closeDialog: {
    title: "When closing the main window...",
    subtitle: "Choose what happens when you click the close button. You can change this anytime in App Settings.",
    trayTitle: "Minimize to System Tray (Run in Background)",
    trayDesc: "Keep Rudderset in the bottom-right notification area so you can reopen it with one click.",
    exitTitle: "Quit Rudderset Completely",
    exitDesc: "Exit the application process immediately and stop running in the background.",
    remember: "Remember my choice (editable in App Settings)",
    cancel: "Cancel",
  },
  settings: {
    tabs: {
      all: "All Settings",
      general: "General & Window",
      appearance: "Appearance & Font",
      language: "Language",
      about: "About & Updates",
    },
    generalTitle: "General & Window Behavior",
    generalDesc: "Configure close button action, system tray presence and setup wizard",
    closeBehaviorLabel: "Main Window Close Action",
    closeBehaviorDesc: "What Rudderset should do when you click the window close (×) button",
    closeAsk: "Ask every time",
    closeTray: "Minimize to tray (background)",
    closeExit: "Quit completely",
    trayStatusLabel: "System Tray Icon",
    trayStatusDesc: "Shown in the Windows bottom-right tray on launch. Left-click to restore the window; right-click for quick actions.",
    trayStatusBadge: "Active on Launch",
    previewCloseDialogBtn: "Preview Close Dialog",
    wizardLabel: "First-Run Setup Wizard",
    wizardDesc: "Reopen the guided setup for theme, accent color, material style and work mode",
    wizardBtn: "Open Setup Wizard",
    resetLabel: "Reset App Preferences",
    resetDesc: "Restore theme, accent, font, scale, language and close behavior to defaults (Windows settings untouched)",
    resetBtn: "Reset to Defaults",
    resetDoneToast: "Rudderset app preferences have been reset to defaults",
    appearanceTitle: "Appearance & Typography",
    appearanceDesc: "Live-preview theme, accent color, surface material, density and typography",
    themeLabel: "Theme",
    themeDesc: "Switch between Light, Dark, or follow Windows 11 system appearance",
    themeLight: "Light",
    themeDark: "Dark",
    themeSystem: "Follow Windows",
    accentLabel: "Accent Color",
    accentDesc: "Primary highlight color for buttons, active tabs and focus rings",
    materialLabel: "Surface Material",
    materialDesc: "Switch between Soft Glass and clean Frosted surface rendering",
    materialSoftGlass: "Soft Glass",
    materialFrosted: "Frosted",
    densityLabel: "Interface Density",
    densityDesc: "Standard provides breathing room; Compact fits more items on screen",
    densityStandard: "Standard",
    densityCompact: "Compact",
    fontFamilyLabel: "Interface Font",
    fontFamilyDesc: "Switch the UI typeface used across Rudderset immediately",
    fontSystem: "System Default",
    fontYahei: "Microsoft YaHei",
    fontSans: "Clean Sans",
    fontMono: "Monospace",
    fontScaleLabel: "Font Scale",
    fontScaleDesc: "Scale UI typography and controls proportionally for your display",
    fontPreviewLabel: "Live Typography Preview",
    fontPreviewSample: "Rudderset — Your Windows, Your Control. Crisp Windows 11 settings control 0123456789",
    languageTitle: "Language",
    languageDesc: "Choose the display language for Rudderset",
    languageLabel: "Interface Language",
    languageNote: "The whole interface, including Windows setting names, descriptions, dialogs and management pages, switches to English.",
    aboutTitle: "About & Updates",
    aboutDesc: "Application version details, GitHub release update check and repository links",
    versionLabel: "Current Version",
    platformLabel: "Build Platform",
    platformValue: "Windows 11 x64 · Tauri 2 + Rust + React",
    licenseLabel: "License",
    licenseValue: "MIT OR Apache-2.0",
    checkUpdateBtn: "Check for Updates",
    checkingUpdate: "Checking latest GitHub release...",
    upToDate: "You are up to date",
    currentVersionStatus: (local: string, remote: string, comparison: number) =>
      comparison > 0
        ? "Newer than latest release (" + local + "; GitHub latest is " + remote + ")"
        : "Up to date (" + local + ")",
    updateAvailable: "New version available",
    openReleasePage: "Open Release Page",
    updateErrorPrefix: "Update check failed: ",
    repoLink: "GitHub Repository",
    releasesLink: "GitHub Releases",
  },
};

export function getStrings(lang: AppLanguage): AppStrings {
  return lang === "en-US" ? EN : ZH;
}
