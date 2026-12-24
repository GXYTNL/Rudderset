use new_settings_domain::{
    CategorySummary, ImplementationStatus, PermissionScope, RiskLevel, SelectOption,
    SettingCategory, SettingControl, SettingItem, SettingValue,
};
use std::collections::HashMap;

pub struct SettingsCatalog {
    items: Vec<SettingItem>,
    index: HashMap<String, usize>,
}

impl Default for SettingsCatalog {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsCatalog {
    pub fn new() -> Self {
        let items = build_catalog_items();
        let mut index = HashMap::with_capacity(items.len());
        for (i, item) in items.iter().enumerate() {
            index.insert(item.id.clone(), i);
        }
        Self { items, index }
    }

    pub fn all(&self) -> &[SettingItem] {
        &self.items
    }

    pub fn get(&self, id: &str) -> Option<&SettingItem> {
        self.index.get(id).map(|&i| &self.items[i])
    }

    pub fn by_category(&self, category: SettingCategory) -> Vec<&SettingItem> {
        self.items
            .iter()
            .filter(|item| item.category == category)
            .collect()
    }

    pub fn category_summaries(&self) -> Vec<CategorySummary> {
        SettingCategory::all()
            .iter()
            .map(|&cat| {
                let items = self.by_category(cat);
                CategorySummary {
                    category: cat,
                    id: cat.id().to_string(),
                    title_zh: cat.title_zh().to_string(),
                    title_en: cat.title_en().to_string(),
                    description_zh: cat.description_zh().to_string(),
                    total_count: items.len(),
                    native_count: items.iter().filter(|i| i.status == ImplementationStatus::Native).count(),
                    managed_count: items.iter().filter(|i| i.status == ImplementationStatus::Managed).count(),
                    uri_count: items.iter().filter(|i| i.status == ImplementationStatus::Uri).count(),
                    read_only_count: items.iter().filter(|i| i.status == ImplementationStatus::ReadOnly).count(),
                    planned_count: items.iter().filter(|i| i.status == ImplementationStatus::Planned).count(),
                }
            })
            .collect()
    }
}

struct ItemBuilder {
    item: SettingItem,
}

impl ItemBuilder {
    fn new(
        id: &str,
        title_zh: &str,
        title_en: &str,
        desc_zh: &str,
        category: SettingCategory,
        sub_zh: &str,
        sub_en: &str,
    ) -> Self {
        Self {
            item: SettingItem {
                id: id.to_string(),
                title_zh: title_zh.to_string(),
                title_en: title_en.to_string(),
                description_zh: desc_zh.to_string(),
                category,
                subcategory_zh: sub_zh.to_string(),
                subcategory_en: sub_en.to_string(),
                pinyin: String::new(),
                pinyin_initials: String::new(),
                aliases: Vec::new(),
                tags: Vec::new(),
                ms_settings_uri: None,
                status: ImplementationStatus::Native,
                risk_level: RiskLevel::Low,
                permission_scope: PermissionScope::User,
                recoverable: true,
                advanced_only: false,
                control: SettingControl::Toggle,
                default_value: SettingValue::Bool(false),
                registry_or_api_hint: String::new(),
                notes_zh: None,
            },
        }
    }

    fn pinyin(mut self, full: &str, initials: &str) -> Self {
        self.item.pinyin = full.to_string();
        self.item.pinyin_initials = initials.to_string();
        self
    }

    fn aliases(mut self, list: &[&str]) -> Self {
        self.item.aliases = list.iter().map(|s| s.to_string()).collect();
        self
    }

    fn tags(mut self, list: &[&str]) -> Self {
        self.item.tags = list.iter().map(|s| s.to_string()).collect();
        self
    }

    fn uri(mut self, uri: &str) -> Self {
        self.item.ms_settings_uri = Some(uri.to_string());
        self
    }

    fn status(mut self, status: ImplementationStatus) -> Self {
        self.item.status = status;
        self
    }

    fn risk(mut self, risk: RiskLevel) -> Self {
        self.item.risk_level = risk;
        self
    }

    fn perm(mut self, perm: PermissionScope) -> Self {
        self.item.permission_scope = perm;
        self
    }

    fn recoverable(mut self, rec: bool) -> Self {
        self.item.recoverable = rec;
        self
    }

    fn advanced(mut self) -> Self {
        self.item.advanced_only = true;
        self
    }

    fn control(mut self, control: SettingControl, default_value: SettingValue) -> Self {
        self.item.control = control;
        self.item.default_value = default_value;
        self
    }

    fn hint(mut self, hint: &str) -> Self {
        self.item.registry_or_api_hint = hint.to_string();
        self
    }

    fn note(mut self, note: &str) -> Self {
        self.item.notes_zh = Some(note.to_string());
        self
    }

    fn build(self) -> SettingItem {
        self.item
    }
}

fn opt(value: &str, zh: &str, en: &str) -> SelectOption {
    SelectOption {
        value: value.to_string(),
        label_zh: zh.to_string(),
        label_en: en.to_string(),
    }
}

fn build_catalog_items() -> Vec<SettingItem> {
    use ImplementationStatus::{Managed, Native, ReadOnly as StatusReadOnly, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;

    vec![
        // ======================== 1. PERSONALIZATION ========================
        ItemBuilder::new(
            "personalization.app_theme",
            "应用深色模式",
            "App Dark Mode",
            "切换 Windows 11 应用窗口的浅色/深色外观模式（即时写入 Personalize 注册表）",
            Personalization, "颜色", "Colors",
        )
        .pinyin("yingyong shense moshi", "yyssms")
        .aliases(&["深色模式", "暗黑模式", "夜间主题", "黑夜模式", "dark mode", "theme", "护眼", "太亮了"])
        .tags(&["theme", "dark", "colors", "quick"])
        .uri("ms-settings:colors")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme (0=Dark, 1=Light)")
        .build(),

        ItemBuilder::new(
            "personalization.system_theme",
            "系统深色模式（任务栏与开始菜单）",
            "System Dark Mode",
            "控制任务栏、开始菜单和系统托盘使用深色或浅色主题",
            Personalization, "颜色", "Colors",
        )
        .pinyin("xitong shense moshi renwulan", "xtssms")
        .aliases(&["系统主题", "任务栏深色", "开始菜单黑色", "system dark mode"])
        .tags(&["theme", "dark", "taskbar", "quick"])
        .uri("ms-settings:colors")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\SystemUsesLightTheme")
        .build(),

        ItemBuilder::new(
            "personalization.transparency",
            "透明与 Mica 亚克力效果",
            "Transparency Effects",
            "开启或关闭 Windows 11 窗口与任务栏的半透明 Mica / Acrylic 视觉效果",
            Personalization, "颜色", "Colors",
        )
        .pinyin("touming xiaoguo yali mica", "tmxg")
        .aliases(&["透明效果", "毛玻璃", "亚克力", "Mica", "acrylic", "流畅度"])
        .tags(&["visual", "performance", "colors", "quick"])
        .uri("ms-settings:colors")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_alignment",
            "任务栏图标对齐方式",
            "Taskbar Alignment",
            "设置 Windows 11 任务栏图标居中显示或左对齐（经典 Windows 布局）",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan duiqi fangshi juzhong zuoduiqi", "rwldq")
        .aliases(&["任务栏左对齐", "任务栏居中", "经典任务栏", "taskbar left", "taskbar center"])
        .tags(&["taskbar", "layout", "quick"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("center", "居中对齐（Win11 默认）", "Center"),
                    opt("left", "左对齐（经典布局）", "Left"),
                ],
            },
            SettingValue::String("center".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarAl (0=Left, 1=Center)")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_widgets",
            "任务栏小组件按钮",
            "Taskbar Widgets",
            "显示或隐藏任务栏左下角的天气/资讯小组件入口",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan xiaozujian tianqi", "rwlxzj")
        .aliases(&["小组件", "关闭天气", "新闻资讯", "widgets"])
        .tags(&["taskbar", "clean"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDa")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_task_view",
            "任务栏任务视图按钮",
            "Task View Button",
            "显示或隐藏任务栏上的多桌面任务视图切换图标",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan renwushitu duozhuomian", "rwst")
        .aliases(&["任务视图", "虚拟桌面按钮", "task view"])
        .tags(&["taskbar"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowTaskViewButton")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_search_mode",
            "任务栏搜索框样式",
            "Taskbar Search Mode",
            "控制任务栏搜索入口为隐藏、仅图标或搜索框",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan sousuokuang yangshi", "rwlss")
        .aliases(&["搜索框", "隐藏搜索栏", "search box"])
        .tags(&["taskbar", "search"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("hidden", "隐藏", "Hidden"),
                    opt("icon", "仅搜索图标", "Search icon only"),
                    opt("box", "搜索框", "Search box"),
                ],
            },
            SettingValue::String("icon".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search\SearchboxTaskbarMode")
        .build(),

        ItemBuilder::new(
            "personalization.classic_context_menu",
            "使用经典右键菜单（展开完整菜单）",
            "Classic Full Context Menu",
            "绕过 Win11 折叠右键菜单，直接显示完整经典右键菜单（需重启 Explorer 生效）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("jingdian youjian caidan", "jdyjcd")
        .aliases(&["右键菜单", "展开更多选项", "Win10右键", "context menu"])
        .tags(&["explorer", "productivity", "quick"])
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32")
        .note("修改后需重启资源管理器（Explorer）或注销重新登录生效，支持一键恢复。")
        .build(),

        ItemBuilder::new(
            "personalization.show_file_extensions",
            "显示文件扩展名",
            "Show File Extensions",
            "在文件资源管理器中始终显示所有文件的扩展名（有助于防范伪装可执行文件）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("xianshi wenjian kuozhanming houzhui", "xswjkzm")
        .aliases(&["文件后缀", "扩展名", "file extensions", "安全"])
        .tags(&["explorer", "security", "quick"])
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\HideFileExt (0=Show)")
        .build(),

        ItemBuilder::new(
            "personalization.show_hidden_files",
            "显示隐藏的文件和文件夹",
            "Show Hidden Files",
            "在文件资源管理器中显示具有隐藏属性的文件与目录",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("xianshi yincang wenjian", "xsycwj")
        .aliases(&["隐藏文件", "hidden files"])
        .tags(&["explorer"])
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Hidden (1=Show, 2=Hide)")
        .build(),

        ItemBuilder::new(
            "personalization.window_animations",
            "窗口动画效果",
            "Window Animation Effects",
            "开启或关闭最小化/最大化与切换窗口时的平滑动画，关闭可提升低配机响应速度",
            Personalization, "视觉效果", "Visual Effects",
        )
        .pinyin("chuangkou donghua xiaoguo", "ckdh")
        .aliases(&["动画效果", "流畅", "animations", "性能优化"])
        .tags(&["visual", "performance"])
        .uri("ms-settings:easeofaccess-visualeffects")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Control Panel\Desktop\WindowMetrics\MinAnimate & SystemParametersInfoW")
        .build(),

        ItemBuilder::new(
            "personalization.wallpaper_uri",
            "桌面背景与幻灯片设置",
            "Desktop Background",
            "打开 Windows 原生桌面背景、幻灯片与聚焦壁纸配置页",
            Personalization, "背景", "Background",
        )
        .pinyin("zhuomian beijing bizhi", "zmbj")
        .aliases(&["壁纸", "换壁纸", "wallpaper", "background"])
        .tags(&["personalization"])
        .uri("ms-settings:personalization-background")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:personalization-background")
        .build(),

        ItemBuilder::new(
            "personalization.lockscreen_uri",
            "锁屏界面设置",
            "Lock Screen",
            "打开 Windows 原生锁屏壁纸与状态信息设置页",
            Personalization, "锁屏界面", "Lock Screen",
        )
        .pinyin("suoping jiemian", "spjm")
        .aliases(&["锁屏", "lock screen"])
        .uri("ms-settings:lockscreen")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:lockscreen")
        .build(),

        // ======================== 2. SYSTEM ========================
        ItemBuilder::new(
            "system.clipboard_history",
            "剪贴板历史记录（Win+V）",
            "Clipboard History",
            "启用多条剪贴板历史记录与常用文本固定功能",
            System, "剪贴板", "Clipboard",
        )
        .pinyin("jiantieban lishi jilu", "jtbls")
        .aliases(&["剪贴板", "Win+V", "复制历史", "clipboard"])
        .tags(&["productivity", "quick"])
        .uri("ms-settings:clipboard")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Clipboard\EnableClipboardHistory")
        .build(),

        ItemBuilder::new(
            "system.storage_sense",
            "存储感知（自动清理临时文件）",
            "Storage Sense",
            "在磁盘空间不足时自动清理临时文件与回收站旧文件",
            System, "存储", "Storage",
        )
        .pinyin("cunchu ganzhi qingli linshi wenjian", "ccgz")
        .aliases(&["存储感知", "自动清理", "C盘满了", "磁盘清理", "storage sense"])
        .tags(&["storage", "clean"])
        .uri("ms-settings:storagesense")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy\01")
        .build(),

        ItemBuilder::new(
            "system.notifications_toast",
            "系统与应用通知横幅",
            "System & App Notifications",
            "开启或静音 Windows 11 右下角弹窗通知（Toast）",
            System, "通知", "Notifications",
        )
        .pinyin("xitong tongzhi hengfu tanchuang", "xttz")
        .aliases(&["关闭通知", "弹窗提醒", "勿扰", "notifications"])
        .tags(&["focus", "notifications", "quick"])
        .uri("ms-settings:notifications")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PushNotifications\ToastEnabled")
        .build(),

        ItemBuilder::new(
            "system.snap_assist",
            "窗口贴靠布局（Snap Assist）",
            "Window Snap Assist",
            "拖动窗口至屏幕边缘或悬停最大化按钮时显示多窗口分屏布局建议",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("chuangkou tiekao fenping buju", "cktk")
        .aliases(&["分屏", "窗口吸附", "多任务", "snap assist"])
        .tags(&["multitasking"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Control Panel\Desktop\WindowArrangementActive")
        .build(),

        ItemBuilder::new(
            "system.power_plan",
            "电源性能模式",
            "Power Performance Plan",
            "在节能、平衡与高性能电源计划之间安全切换（写入前记录原始 GUID）",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("dianyuan xingneng moshi jieneng gaoxingneng", "dyxn")
        .aliases(&["电源计划", "高性能模式", "省电模式", "平衡模式", "power plan", "续航"])
        .tags(&["power", "performance", "quick"])
        .uri("ms-settings:powersleep")
        .status(Managed).risk(Medium).perm(User)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("power_saver", "最佳能效（节能）", "Best power efficiency"),
                    opt("balanced", "平衡（推荐）", "Balanced"),
                    opt("high_performance", "最佳性能（高性能）", "Best performance"),
                ],
            },
            SettingValue::String("balanced".to_string()),
        )
        .hint("PowerGetActiveScheme / PowerSetActiveScheme (powrprof.dll)")
        .build(),

        ItemBuilder::new(
            "system.remote_desktop",
            "远程桌面（RDP）开关",
            "Remote Desktop (RDP)",
            "允许通过远程桌面协议连接到此电脑（高风险网络入口，需要管理员权限）",
            System, "远程桌面", "Remote Desktop",
        )
        .pinyin("yuancheng zhuomian rdp", "yczm")
        .aliases(&["远程连接", "RDP", "remote desktop"])
        .tags(&["remote", "security"])
        .uri("ms-settings:remotedesktop")
        .status(Native).risk(High).perm(Admin)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\Terminal Server\fDenyTSConnections (0=Enabled, 1=Disabled)")
        .note("开启远程桌面会暴露 3389 端口，请确保账户密码足够强并配置防火墙规则。")
        .build(),

        ItemBuilder::new(
            "system.display_uri",
            "显示器分辨率、刷新率与 HDR",
            "Display Resolution, Refresh Rate & HDR",
            "打开 Windows 原生显示设置页面调整分辨率、缩放比例、多屏排列与 HDR",
            System, "屏幕", "Display",
        )
        .pinyin("xianshiqi fenbianlv shuaxinlv hdr", "xsq")
        .aliases(&["屏幕", "分辨率", "刷新率", "165Hz", "缩放", "HDR", "display"])
        .uri("ms-settings:display")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:display")
        .build(),

        ItemBuilder::new(
            "system.sound_uri",
            "声音输出、输入与混音器",
            "Sound Output, Input & Mixer",
            "打开 Windows 原生声音设备与音量合成器设置",
            System, "声音", "Sound",
        )
        .pinyin("shengyin yinliang maikefeng erji", "syyl")
        .aliases(&["音量", "耳机", "麦克风", "扬声器", "sound", "audio"])
        .uri("ms-settings:sound")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:sound")
        .build(),

        ItemBuilder::new(
            "system.about_info",
            "设备规格与系统版本信息",
            "Device Specifications & OS Info",
            "只读展示当前主机名、操作系统版本、CPU、内存与系统运行时间",
            System, "系统信息", "About",
        )
        .pinyin("shebei guige xitong banben guanyu", "sbgg")
        .aliases(&["关于本机", "电脑配置", "系统版本", "about", "specs"])
        .uri("ms-settings:about")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("Windows 11 / Host Telemetry".to_string()))
        .hint("sysinfo::System + RtlGetVersion")
        .build(),

        // ======================== 3. BLUETOOTH & DEVICES ========================
        ItemBuilder::new(
            "devices.mouse_speed",
            "鼠标指针移动速度",
            "Mouse Pointer Speed",
            "调整鼠标指针灵敏度（1 最慢 — 20 最快，默认 10）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("shubiao zhizhen yidong sudu lingmindu", "sbsd")
        .aliases(&["鼠标速度", "DPI", "鼠标灵敏度", "mouse speed"])
        .tags(&["input", "mouse"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Range { min: 1, max: 20, step: 1, unit: "档".to_string() }, SettingValue::Int(10))
        .hint(r"HKCU\Control Panel\Mouse\MouseSensitivity & SPI_SETMOUSESPEED")
        .build(),

        ItemBuilder::new(
            "devices.mouse_scroll_lines",
            "鼠标滚轮每次滚动行数",
            "Mouse Wheel Scroll Lines",
            "设置鼠标滚轮滚动一格时页面滚动的行数（1 — 20，默认 3）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("shubiao gunlun gundong hangshu", "sbgl")
        .aliases(&["滚轮速度", "scroll lines"])
        .tags(&["input", "mouse"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Range { min: 1, max: 20, step: 1, unit: "行".to_string() }, SettingValue::Int(3))
        .hint(r"HKCU\Control Panel\Desktop\WheelScrollLines")
        .build(),

        ItemBuilder::new(
            "devices.enhance_pointer_precision",
            "提高指针精确度（鼠标加速）",
            "Enhance Pointer Precision",
            "开启或关闭 Windows 鼠标加速度（FPS 游戏玩家通常建议关闭以保持线性手感）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("tigao zhizhen jingquedu shubiao jiasu", "sbjs")
        .aliases(&["鼠标加速", "FPS", "pointer precision", "mouse accel"])
        .tags(&["input", "gaming"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Control Panel\Mouse\MouseSpeed / MouseThreshold1 / MouseThreshold2")
        .build(),

        ItemBuilder::new(
            "devices.bluetooth_uri",
            "蓝牙设备配对与管理",
            "Bluetooth Devices",
            "打开 Windows 原生蓝牙配对、音频连接与设备管理页面",
            BluetoothAndDevices, "蓝牙", "Bluetooth",
        )
        .pinyin("lanya shebei peidui", "lysb")
        .aliases(&["蓝牙", "连耳机", "bluetooth"])
        .uri("ms-settings:bluetooth")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:bluetooth")
        .build(),

        ItemBuilder::new(
            "devices.printers_uri",
            "打印机和扫描仪",
            "Printers & Scanners",
            "打开 Windows 原生打印机队列与扫描仪管理页面",
            BluetoothAndDevices, "打印机", "Printers",
        )
        .pinyin("dayinji saomiaoyi", "dyj")
        .aliases(&["打印机", "printers"])
        .uri("ms-settings:printers")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:printers")
        .build(),

        // ======================== 4. NETWORK & INTERNET ========================
        ItemBuilder::new(
            "network.proxy_enable",
            "系统 HTTP/HTTPS 代理开关",
            "System Proxy Toggle",
            "开启或关闭当前用户的 Windows Internet Settings 系统代理（支持修改前快照与验证）",
            NetworkAndInternet, "代理", "Proxy",
        )
        .pinyin("xitong daili kaiguan proxy", "xtdl")
        .aliases(&["代理", "梯子", "Clash", "proxy", "网络代理"])
        .tags(&["network", "proxy", "quick"])
        .uri("ms-settings:network-proxy")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ProxyEnable")
        .build(),

        ItemBuilder::new(
            "network.proxy_server",
            "系统代理服务器地址",
            "System Proxy Server Address",
            "配置系统代理地址与端口（例如 127.0.0.1:7890）",
            NetworkAndInternet, "代理", "Proxy",
        )
        .pinyin("xitong daili fuwuqi dizhi duankou", "dlfwq")
        .aliases(&["代理端口", "代理地址", "127.0.0.1", "proxy server"])
        .tags(&["network", "proxy"])
        .uri("ms-settings:network-proxy")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Text { placeholder: "例如 127.0.0.1:7890".to_string() }, SettingValue::String("127.0.0.1:7890".to_string()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ProxyServer")
        .build(),

        ItemBuilder::new(
            "network.dns_profile",
            "首选 DNS 解析策略",
            "Preferred DNS Profile",
            "选择常见公共 DNS 方案或恢复 DHCP 自动获取（修改网卡 DNS 需管理员权限）",
            NetworkAndInternet, "DNS", "DNS",
        )
        .pinyin("dns jiexi celue wangluo", "dns")
        .aliases(&["DNS", "223.5.5.5", "1.1.1.1", "8.8.8.8", "网速慢", "打不开网页"])
        .tags(&["network", "dns"])
        .uri("ms-settings:network-status")
        .status(Managed).risk(High).perm(Admin)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("dhcp", "自动获取（DHCP）", "Automatic (DHCP)"),
                    opt("alidns", "阿里 DNS (223.5.5.5 / 223.6.6.6)", "AliDNS"),
                    opt("cloudflare", "Cloudflare (1.1.1.1 / 1.0.0.1)", "Cloudflare"),
                    opt("google", "Google DNS (8.8.8.8 / 8.8.4.4)", "Google DNS"),
                ],
            },
            SettingValue::String("dhcp".to_string()),
        )
        .hint("Netsh / IP Helper API (SetInterfaceDnsSettings) + Backup previous DNS")
        .build(),

        ItemBuilder::new(
            "network.wifi_uri",
            "WLAN 无线网络连接",
            "Wi-Fi Networks",
            "打开 Windows 原生 Wi-Fi 列表、已知网络与密码管理",
            NetworkAndInternet, "WLAN", "Wi-Fi",
        )
        .pinyin("wuxian wangluo wifi wlan", "wifi")
        .aliases(&["WiFi", "无线网", "WLAN"])
        .uri("ms-settings:network-wifi")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:network-wifi")
        .build(),

        ItemBuilder::new(
            "network.vpn_uri",
            "VPN 配置管理",
            "VPN Connections",
            "打开 Windows 原生 VPN 连接配置页",
            NetworkAndInternet, "VPN", "VPN",
        )
        .pinyin("vpn lianjie", "vpn")
        .aliases(&["VPN"])
        .uri("ms-settings:network-vpn")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:network-vpn")
        .build(),

        // ======================== 5. APPS ========================
        ItemBuilder::new(
            "apps.startup_impact_view",
            "开机启动项管理（移步高级管理）",
            "Startup Apps Manager",
            "统一查看 HKCU/HKLM Run 注册表启动项并支持安全禁用与快照恢复",
            Apps, "启动", "Startup",
        )
        .pinyin("kaiji qidongxiang guanli", "kjqdx")
        .aliases(&["启动项", "开机加速", "自启动", "startup apps"])
        .tags(&["startup", "performance"])
        .uri("ms-settings:startupapps")
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::ReadOnly, SettingValue::String("在左侧「高级系统管理 -> 启动项」中操作".to_string()))
        .hint(r"HKCU & HKLM \Software\Microsoft\Windows\CurrentVersion\Run")
        .build(),

        ItemBuilder::new(
            "apps.default_apps_uri",
            "默认应用与文件关联",
            "Default Apps",
            "打开 Windows 原生默认浏览器、媒体播放器与文件扩展名关联设置",
            Apps, "默认应用", "Default Apps",
        )
        .pinyin("moren yingyong wenjian guanlian", "mryy")
        .aliases(&["默认浏览器", "默认软件", "default apps"])
        .uri("ms-settings:defaultapps")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:defaultapps")
        .build(),

        ItemBuilder::new(
            "apps.installed_apps_uri",
            "已安装的应用列表",
            "Installed Apps",
            "在高级管理中只读盘点已安装软件，或跳转 Windows 原生应用卸载页",
            Apps, "已安装的应用", "Installed Apps",
        )
        .pinyin("yianzhuang yingyong xiezai", "yazyy")
        .aliases(&["卸载软件", "应用管理", "installed apps"])
        .uri("ms-settings:appsfeatures")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:appsfeatures")
        .build(),

        // ======================== 6. ACCOUNTS ========================
        ItemBuilder::new(
            "accounts.signin_options_uri",
            "Windows Hello 与登录选项",
            "Sign-in Options",
            "打开 Windows 原生 PIN、指纹、人脸识别与密码管理页",
            Accounts, "登录选项", "Sign-in options",
        )
        .pinyin("denglu xuanxiang mima pin", "dlxx")
        .aliases(&["密码", "PIN码", "Windows Hello", "指纹", "人脸"])
        .uri("ms-settings:signinoptions")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:signinoptions")
        .build(),

        ItemBuilder::new(
            "accounts.your_info_uri",
            "账户信息与本地/Microsoft 账户",
            "Your Account Info",
            "打开 Windows 原生账户信息设置页面",
            Accounts, "你的信息", "Your info",
        )
        .pinyin("zhanghu xinxi yonghu", "zhxx")
        .aliases(&["微软账户", "本地账户", "头像", "account"])
        .uri("ms-settings:yourinfo")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:yourinfo")
        .build(),

        // ======================== 7. TIME & LANGUAGE ========================
        ItemBuilder::new(
            "time.show_seconds_in_clock",
            "任务栏时钟显示秒数",
            "Show Seconds in System Tray Clock",
            "在 Windows 11 右下角系统托盘时钟中精确显示秒数",
            TimeAndLanguage, "日期和时间", "Date & time",
        )
        .pinyin("renwulan shizhong xianshi miaoshu", "szxsms")
        .aliases(&["显示秒", "时间秒数", "时钟", "seconds in clock"])
        .tags(&["time", "taskbar", "quick"])
        .uri("ms-settings:dateandtime")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowSecondsInSystemClock")
        .build(),

        ItemBuilder::new(
            "time.date_time_uri",
            "日期、时间与自动时区同步",
            "Date, Time & Timezone",
            "打开 Windows 原生时区、NTP 时间服务器同步与格式设置",
            TimeAndLanguage, "日期和时间", "Date & time",
        )
        .pinyin("riqi shijian shiqu tongbu", "rqsj")
        .aliases(&["时区", "校准时间", "date and time"])
        .uri("ms-settings:dateandtime")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:dateandtime")
        .build(),

        ItemBuilder::new(
            "time.language_uri",
            "显示语言与输入法管理",
            "Language & Input Method",
            "打开 Windows 原生系统语言、地区与中文/英文输入法设置",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("yuyan shurufa quyu", "yysrf")
        .aliases(&["输入法", "语言", "键盘布局", "language"])
        .uri("ms-settings:regionlanguage")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:regionlanguage")
        .build(),

        // ======================== 8. GAMING ========================
        ItemBuilder::new(
            "gaming.game_mode",
            "Windows 游戏模式（Game Mode）",
            "Game Mode",
            "运行游戏时自动优化后台调度并减少系统通知与更新干扰",
            Gaming, "游戏模式", "Game Mode",
        )
        .pinyin("youxi moshi game mode", "yxms")
        .aliases(&["游戏模式", "帧率", "FPS优化", "三角洲", "原神", "game mode"])
        .tags(&["gaming", "performance", "quick"])
        .uri("ms-settings:gaming-gamemode")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\GameBar\AutoGameModeEnabled")
        .build(),

        ItemBuilder::new(
            "gaming.game_bar",
            "Xbox Game Bar 悬浮层",
            "Xbox Game Bar Overlay",
            "开启或关闭 Win+G 游戏悬浮录制栏（部分竞技游戏关闭可减少叠层开销）",
            Gaming, "Game Bar", "Game Bar",
        )
        .pinyin("xbox game bar xuanfuceng", "gamebar")
        .aliases(&["Win+G", "录屏悬浮层", "Xbox", "game bar"])
        .tags(&["gaming"])
        .uri("ms-settings:gaming-gamebar")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\AppCaptureEnabled")
        .build(),

        ItemBuilder::new(
            "gaming.graphics_uri",
            "图形性能首选项（GPU 分配与硬件加速）",
            "Graphics Performance & Hardware GPU Scheduling",
            "打开 Windows 原生图形设置，为具体游戏指定独立显卡（如 RTX 3060）",
            Gaming, "图形", "Graphics",
        )
        .pinyin("tuxing xingneng xianka gpu", "txxn")
        .aliases(&["独显", "显卡设置", "GPU", "DLSS", "graphics"])
        .uri("ms-settings:display-advancedgraphics")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:display-advancedgraphics")
        .build(),

        // ======================== 9. ACCESSIBILITY ========================
        ItemBuilder::new(
            "accessibility.always_show_scrollbars",
            "始终显示窗口滚动条",
            "Always Show Scrollbars",
            "禁用 Windows 11 自动隐藏滚动条行为，始终保持滚动条可见",
            Accessibility, "视觉效果", "Visual effects",
        )
        .pinyin("shizhong xianshi gundongtiao", "xsgdt")
        .aliases(&["滚动条", "scrollbars"])
        .tags(&["accessibility", "visual"])
        .uri("ms-settings:easeofaccess-visualeffects")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Control Panel\Accessibility\DynamicScrollbars (0=Always Show)")
        .build(),

        ItemBuilder::new(
            "accessibility.text_scale_uri",
            "文本大小与放大镜",
            "Text Size & Magnifier",
            "打开 Windows 原生字体缩放与视觉辅助页面",
            Accessibility, "视觉", "Vision",
        )
        .pinyin("wenben daxiao fangdajing ziti", "wbdx")
        .aliases(&["字体大小", "放大镜", "text size"])
        .uri("ms-settings:easeofaccess-display")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:easeofaccess-display")
        .build(),

        // ======================== 10. PRIVACY & SECURITY ========================
        ItemBuilder::new(
            "privacy.advertising_id",
            "个性化广告 ID",
            "Advertising ID",
            "允许或禁止应用使用 Windows 广告 ID 进行跨应用个性化推荐",
            PrivacyAndSecurity, "常规隐私", "General",
        )
        .pinyin("gexinghua guanggao id yinsi", "ggid")
        .aliases(&["广告ID", "关闭广告", "隐私保护", "advertising id"])
        .tags(&["privacy", "quick"])
        .uri("ms-settings:privacy-general")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo\Enabled")
        .build(),

        ItemBuilder::new(
            "privacy.tailored_experiences",
            "基于诊断数据的定制体验与推荐",
            "Tailored Experiences",
            "控制 Microsoft 是否使用诊断数据提供个性化提示、广告和建议",
            PrivacyAndSecurity, "诊断和反馈", "Diagnostics & feedback",
        )
        .pinyin("dingzhi tiyan tuijian zhenduan", "dzty")
        .aliases(&["关闭推荐", "微软广告", "定制体验", "tailored experiences"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-feedback")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Privacy\TailoredExperiencesWithDiagnosticDataEnabled")
        .build(),

        ItemBuilder::new(
            "privacy.activity_history",
            "在此设备上存储活动历史记录",
            "Store Activity History",
            "控制是否在本地收集应用和浏览活动历史记录",
            PrivacyAndSecurity, "活动历史记录", "Activity history",
        )
        .pinyin("huodong lishi jilu yinsi", "hdls")
        .aliases(&["活动历史", "隐私", "activity history"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-activityhistory")
        .status(Native).risk(Medium).perm(Admin)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System\EnableActivityFeed")
        .build(),

        ItemBuilder::new(
            "privacy.diagnostic_level",
            "诊断数据遥测级别（仅必需 / 可选）",
            "Diagnostic Telemetry Level",
            "限制 Windows 诊断数据上报级别（修改系统策略需管理员权限，不破坏安全更新）",
            PrivacyAndSecurity, "诊断和反馈", "Diagnostics & feedback",
        )
        .pinyin("zhenduan shuju yaoce jibie", "zdsj")
        .aliases(&["遥测", "诊断数据", "telemetry"])
        .tags(&["privacy", "advanced"])
        .uri("ms-settings:privacy-feedback")
        .status(Native).risk(High).perm(Admin).advanced()
        .control(
            SettingControl::Select {
                options: vec![
                    opt("required", "仅必需诊断数据（Level 1）", "Required only (1)"),
                    opt("optional", "必需 + 可选诊断数据（Level 3）", "Optional (3)"),
                ],
            },
            SettingValue::String("required".to_string()),
        )
        .hint(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection\AllowTelemetry")
        .build(),

        ItemBuilder::new(
            "privacy.defender_status",
            "Microsoft Defender 防病毒状态（只读）",
            "Microsoft Defender Status (Read-Only)",
            "安全展示实时保护与病毒库状态。遵循安全原则，不提供静默关闭 Defender 的破坏性操作。",
            PrivacyAndSecurity, "Windows 安全中心", "Windows Security",
        )
        .pinyin("defender shadu fangbingdu anquan", "defender")
        .aliases(&["杀毒软件", "安全中心", "防火墙", "Windows Defender"])
        .tags(&["security"])
        .uri("ms-settings:windowsdefender")
        .status(StatusReadOnly).risk(Critical).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("实时保护已启用".to_string()))
        .hint("WMI SecurityCenter2 (Read-Only) + ms-settings:windowsdefender")
        .build(),

        // ======================== 11. WINDOWS UPDATE ========================
        ItemBuilder::new(
            "update.active_hours",
            "Windows 更新活动时间窗口",
            "Windows Update Active Hours",
            "设置日常使用电脑的时段，避免系统在工作或游戏期间自动重启安装更新",
            WindowsUpdate, "高级选项", "Advanced options",
        )
        .pinyin("gengxin huodong shijian bimian chongqi", "gxhdsj")
        .aliases(&["活动时间", "防止自动重启", "更新重启", "active hours"])
        .tags(&["update"])
        .uri("ms-settings:windowsupdate-options")
        .status(Native).risk(Medium).perm(Admin)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("08:00-23:00", "08:00 — 23:00（白天与晚间）", "08:00 - 23:00"),
                    opt("09:00-01:00", "09:00 — 次日 01:00（夜猫子模式）", "09:00 - 01:00"),
                    opt("10:00-02:00", "10:00 — 次日 02:00", "10:00 - 02:00"),
                ],
            },
            SettingValue::String("08:00-23:00".to_string()),
        )
        .hint(r"HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings\ActiveHoursStart / ActiveHoursEnd")
        .note("遵循微软官方支持边界：不使用已废弃的 IAutomaticUpdates::Pause，不破坏安全更新服务。")
        .build(),

        ItemBuilder::new(
            "update.delivery_optimization_p2p",
            "传递优化（允许从其他电脑 P2P 下载更新）",
            "Delivery Optimization P2P",
            "控制 Windows 更新是否使用本地网络或互联网 P2P 分发带宽",
            WindowsUpdate, "传递优化", "Delivery Optimization",
        )
        .pinyin("chuandi youhua p2p gengxin", "cdyh")
        .aliases(&["传递优化", "P2P上传", "更新占网速", "delivery optimization"])
        .tags(&["update", "network"])
        .uri("ms-settings:delivery-optimization")
        .status(Native).risk(Medium).perm(Admin)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\DeliveryOptimization\Config\DODownloadMode")
        .build(),

        ItemBuilder::new(
            "update.windows_update_uri",
            "检查 Windows 更新与安全补丁",
            "Check for Windows Updates",
            "打开 Windows 原生更新中心查看补丁状态、可选更新与更新历史",
            WindowsUpdate, "Windows 更新", "Windows Update",
        )
        .pinyin("jiancha windows gengxin buding", "jcgx")
        .aliases(&["系统更新", "检查更新", "关更新", "windows update"])
        .uri("ms-settings:windowsupdate")
        .status(Uri).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::UriLink, SettingValue::None)
        .hint("ShellExecuteW -> ms-settings:windowsupdate")
        .build(),

        // ======================== 12. ADVANCED MANAGEMENT ========================
        ItemBuilder::new(
            "advanced.uac_prompt_policy",
            "UAC 用户账户控制提示级别",
            "UAC Prompt Behavior",
            "调整管理员提权时的安全桌面确认级别（CRITICAL 级安全操作，必须二次确认）",
            AdvancedManagement, "安全策略", "Security Policy",
        )
        .pinyin("uac yonghu zhanghu kongzhi tishi", "uac")
        .aliases(&["UAC", "管理员弹窗", "权限提示"])
        .tags(&["security", "advanced"])
        .status(Managed).risk(Critical).perm(Admin).advanced()
        .control(
            SettingControl::Select {
                options: vec![
                    opt("always_notify", "始终通知（最高安全）", "Always notify"),
                    opt("default_dim", "仅应用尝试更改计算机时通知（推荐默认）", "Default (secure desktop)"),
                    opt("no_dim", "通知但不降低桌面亮度", "Notify without dimming"),
                ],
            },
            SettingValue::String("default_dim".to_string()),
        )
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\ConsentPromptBehaviorAdmin")
        .note("绝不提供彻底关闭 UAC 的选项；任何变更均需 CRITICAL 二次确认并生成强制快照。")
        .build(),

        ItemBuilder::new(
            "advanced.flush_dns_cache",
            "刷新系统 DNS 解析缓存",
            "Flush DNS Resolver Cache",
            "清理本地 DNS 缓存以解决域名解析过期或代理切换后无法访问的问题",
            AdvancedManagement, "网络维护", "Network Maintenance",
        )
        .pinyin("shuaxin dns huancun", "sxdns")
        .aliases(&["清DNS", "刷新DNS", "flush dns", "网络修复"])
        .tags(&["network", "advanced"])
        .status(Managed).risk(Low).perm(User).recoverable(false).advanced()
        .control(SettingControl::Action { action_label: "立即刷新 DNS 缓存".to_string() }, SettingValue::String("ready".to_string()))
        .hint("DnsFlushResolverCache (dnsapi.dll)")
        .build(),

        ItemBuilder::new(
            "advanced.restart_explorer",
            "安全重启文件资源管理器（Explorer）",
            "Restart Windows Explorer",
            "使任务栏、右键菜单、扩展名等视觉与外壳设置立即生效，无需注销系统",
            AdvancedManagement, "系统外壳", "System Shell",
        )
        .pinyin("chongqi ziyuan guanliqi explorer", "cqzyglq")
        .aliases(&["重启桌面", "刷新任务栏", "restart explorer"])
        .tags(&["explorer", "advanced"])
        .status(Managed).risk(Medium).perm(User).recoverable(false).advanced()
        .control(SettingControl::Action { action_label: "重启 Explorer.exe".to_string() }, SettingValue::String("running".to_string()))
        .hint("WM_CLOSE / Terminate & ShellExecuteW explorer.exe")
        .build(),

        // ======================== 13. INTEGRATION CENTER (ONE-CLICK WIN11 REPLACEMENT) ========================
        ItemBuilder::new(
            "integration.win_i_hotkey",
            "一键接管 Win+I 快捷键打开 New Settings",
            "Intercept Win+I Hotkey",
            "通过安全可逆的全局快捷键/壳层钩子响应 Win+I 打开 New Settings（绝不破坏、删除或篡改 SystemSettings.exe）",
            IntegrationCenter, "快捷键接管", "Hotkey Integration",
        )
        .pinyin("yijian jieguan wini kuaijiejian tidai win11 shezhi", "yjtd")
        .aliases(&["一键替代", "Win+I", "替代系统设置", "快捷键接管", "replace settings", "hotkey"])
        .tags(&["integration", "quick"])
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint("Windows Low-Level Keyboard Hook / Tray Agent (100% Reversible, SystemSettings.exe Untouched)")
        .note("Windows 11 受 TrustedInstaller 保护 SystemSettings.exe，本方案完全不修改系统受保护文件，随时可一键还原默认。")
        .build(),

        ItemBuilder::new(
            "integration.protocol_handler",
            "注册 new-settings:// 自定义协议",
            "Register new-settings:// Protocol",
            "在当前用户注册表注册 new-settings:// 协议，便于从命令行、脚本、开始菜单或快捷方式直接呼出指定设置页",
            IntegrationCenter, "协议集成", "Protocol Handler",
        )
        .pinyin("zhuce xieyi new-settings protocol", "zcxy")
        .aliases(&["协议注册", "URL协议", "new-settings://", "protocol"])
        .tags(&["integration"])
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Classes\new-settings\shell\open\command")
        .build(),

        ItemBuilder::new(
            "integration.auto_start_tray",
            "开机静默驻留托盘（极速呼出）",
            "Auto-Start in System Tray",
            "登录 Windows 后在系统托盘常驻轻量进程，确保按下 Win+I 或 Ctrl+K 时毫秒级唤起界面",
            IntegrationCenter, "驻留与启动", "Tray & Startup",
        )
        .pinyin("kaiji jingmo zhuliu tuopan jisu huchu", "kjtuopan")
        .aliases(&["开机自启", "托盘驻留", "秒开", "auto start", "tray"])
        .tags(&["integration"])
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run\NewSettings")
        .build(),

        ItemBuilder::new(
            "integration.start_menu_pin",
            "在开始菜单与桌面创建「新设置」快捷入口",
            "Create Start Menu & Desktop Shortcuts",
            "创建标准 .lnk 快捷方式以便固定到任务栏与开始菜单，替代系统设置图标位置",
            IntegrationCenter, "快捷方式", "Shortcuts",
        )
        .pinyin("kaishi caidan zhuomian kuaijiefangshi renwulan", "kscdkj")
        .aliases(&["固定任务栏", "开始菜单图标", "桌面快捷方式", "pin taskbar"])
        .tags(&["integration"])
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\New Settings.lnk")
        .build(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_covers_all_categories_and_unique_ids() {
        let catalog = SettingsCatalog::new();
        assert!(catalog.all().len() >= 40, "expected comprehensive catalog");

        let mut ids = HashSet::new();
        for item in catalog.all() {
            assert!(ids.insert(&item.id), "duplicate setting id: {}", item.id);
            assert!(!item.title_zh.is_empty());
            assert!(!item.title_en.is_empty());
            assert!(!item.pinyin.is_empty(), "missing pinyin for {}", item.id);
            assert!(!item.pinyin_initials.is_empty(), "missing initials for {}", item.id);
            if item.status == ImplementationStatus::Uri {
                assert!(item.ms_settings_uri.is_some(), "URI item {} missing ms_settings_uri", item.id);
            }
        }

        let summaries = catalog.category_summaries();
        assert_eq!(summaries.len(), SettingCategory::all().len());
        for s in summaries {
            assert!(s.total_count > 0, "category {:?} has 0 items", s.category);
        }
    }
}
