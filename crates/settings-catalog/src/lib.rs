mod time_zones;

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
        self.category_summaries_for_mode(None)
    }

    /// When `standard_mode` is Some(true), advanced_only items are excluded from counts.
    pub fn category_summaries_for_mode(&self, standard_mode: Option<bool>) -> Vec<CategorySummary> {
        SettingCategory::all()
            .iter()
            .map(|&cat| {
                let items: Vec<_> = self
                    .by_category(cat)
                    .into_iter()
                    .filter(|item| !(standard_mode == Some(true) && item.advanced_only))
                    .collect();
                CategorySummary {
                    category: cat,
                    id: cat.id().to_string(),
                    title_zh: cat.title_zh().to_string(),
                    title_en: cat.title_en().to_string(),
                    description_zh: cat.description_zh().to_string(),
                    total_count: items.len(),
                    native_count: items.iter().filter(|i| i.status == ImplementationStatus::Native).count(),
                    app_preference_count: items.iter().filter(|i| i.status == ImplementationStatus::AppPreference).count(),
                    managed_count: items.iter().filter(|i| i.status == ImplementationStatus::Managed).count(),
                    uri_count: items.iter().filter(|i| i.status == ImplementationStatus::Uri).count(),
                    read_only_count: items.iter().filter(|i| i.status == ImplementationStatus::ReadOnly).count(),
                    planned_count: items.iter().filter(|i| i.status == ImplementationStatus::Planned).count(),
                    unsupported_count: items.iter().filter(|i| i.status == ImplementationStatus::Unsupported).count(),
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
                value_source_hint_zh: None,
                requires_restart: false,
                policy_may_lock: false,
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

    fn source_hint(mut self, hint: &str) -> Self {
        self.item.value_source_hint_zh = Some(hint.to_string());
        self
    }

    fn requires_restart(mut self) -> Self {
        self.item.requires_restart = true;
        self
    }

    fn policy_may_lock(mut self) -> Self {
        self.item.policy_may_lock = true;
        self
    }

    fn build(self) -> SettingItem {
        self.item
    }
}

pub(crate) fn opt(value: &str, zh: &str, en: &str) -> SelectOption {
    SelectOption {
        value: value.to_string(),
        label_zh: zh.to_string(),
        label_en: en.to_string(),
    }
}

fn build_catalog_items() -> Vec<SettingItem> {

    let mut items = Vec::with_capacity(389);
    // catalog chunks
    push_catalog_chunk_0(&mut items);
    push_catalog_chunk_1(&mut items);
    push_catalog_chunk_2(&mut items);
    push_catalog_chunk_3(&mut items);
    push_catalog_chunk_4(&mut items);
    push_catalog_chunk_5(&mut items);
    push_catalog_chunk_6(&mut items);
    push_catalog_chunk_7(&mut items);
    push_catalog_chunk_8(&mut items);
    push_catalog_chunk_9(&mut items);
    push_catalog_chunk_10(&mut items);
    push_catalog_chunk_11(&mut items);
    push_catalog_chunk_12(&mut items);
    push_catalog_chunk_13(&mut items);
    push_catalog_chunk_14(&mut items);
    push_catalog_chunk_15(&mut items);
    push_catalog_chunk_16(&mut items);
    push_catalog_chunk_17(&mut items);
    items
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_0(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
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
            "personalization.color_prevalence_start",
            "在开始菜单和任务栏上显示强调色",
            "Show accent color on Start and taskbar",
            "在深色系统模式下，把强调色应用到开始菜单与任务栏（或仅任务栏）",
            Personalization, "颜色", "Colors",
        )
        .pinyin("kaishi renwulan qiangdiao se", "ksrw")
        .aliases(&["开始强调色", "任务栏强调色", "ColorPrevalence", "accent on start", "accent on taskbar"])
        .tags(&["personalization", "colors"])
        .uri("ms-settings:colors")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("off", "关闭", "Off"),
                opt("start_taskbar", "开始菜单和任务栏", "Start and taskbar"),
                opt("taskbar_only", "仅任务栏", "Taskbar only"),
            ],
        }, SettingValue::String("off".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\ColorPrevalence (0=off,1=start+taskbar,2=taskbar only)")
        .note("Native：写入 Personalize\\ColorPrevalence 并回读。开始菜单+任务栏通常需系统深色模式才可见。")
        .source_hint("Themes\\Personalize\\ColorPrevalence")
        .build(),

        ItemBuilder::new(
            "personalization.color_prevalence_titlebars",
            "在标题栏和窗口边框上显示强调色",
            "Show accent color on title bars and window borders",
            "把强调色应用到窗口标题栏与边框",
            Personalization, "颜色", "Colors",
        )
        .pinyin("biaotilan chuangkou biankuang qiangdiao se", "btl")
        .aliases(&["标题栏强调色", "窗口边框颜色", "title bar accent", "ColorPrevalence DWM"])
        .tags(&["personalization", "colors"])
        .uri("ms-settings:colors")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\DWM\ColorPrevalence")
        .note("Native：写入 DWM\\ColorPrevalence 并回读；与强调色色值分开控制。")
        .source_hint("DWM\\ColorPrevalence")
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
            "personalization.taskbar_end_task",
            "任务栏结束任务",
            "Taskbar end task",
            "在任务栏应用右键菜单中显示「结束任务」（Win11 开发者/任务栏选项）",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan jieshu renwu end task", "rwljs")
        .aliases(&["结束任务", "taskbar end task", "强制结束"])
        .tags(&["taskbar", "quick"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarEndTask")
        .note("Native：写入 TaskbarEndTask 并回读。资源管理器可能需刷新后菜单才更新。")
        .source_hint("Explorer Advanced TaskbarEndTask")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_combine",
            "合并任务栏按钮",
            "Combine taskbar buttons",
            "始终合并、任务栏满时合并、或从不合并任务栏按钮",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("hebing renwulan anniu", "hbrwl")
        .aliases(&["合并按钮", "从不合并", "taskbar combine", "grouped buttons"])
        .tags(&["taskbar", "layout"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("always", "始终合并", "Always"),
                    opt("when_full", "任务栏满时合并", "When taskbar is full"),
                    opt("never", "从不合并", "Never"),
                ],
            },
            SettingValue::String("always".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarGlomLevel (0/1/2)")
        .note("Native：TaskbarGlomLevel 回读验证。部分 Win11 版本还受 TaskbarSi 等影响。")
        .source_hint("Explorer Advanced TaskbarGlomLevel")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_autohide",
            "自动隐藏任务栏",
            "Automatically hide the taskbar",
            "在桌面模式下自动隐藏任务栏，鼠标移到边缘时显示",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("zidong yincang renwulan", "zdyc")
        .aliases(&["隐藏任务栏", "auto-hide taskbar", "autohide", "StuckRects3"])
        .tags(&["taskbar", "layout", "quick"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SHAppBarMessage(ABM_GETSTATE/SETSTATE) + HKCUSoftwareMicrosoftWindowsCurrentVersionExplorerStuckRects3Settings[8] bit0")
        .note("Native：SHAppBarMessage 实时读写并回读；StuckRects3 同步持久化。不重启 Explorer。")
        .source_hint("SHAppBarMessage + StuckRects3")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_badges",
            "在任务栏应用上显示徽章",
            "Show badges on taskbar apps",
            "在任务栏应用图标上显示通知徽章（未读数等）",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan huizhang", "rwlh")
        .aliases(&["任务栏徽章", "TaskbarBadges", "notification badges"])
        .tags(&["taskbar", "notifications"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCUSoftwareMicrosoftWindowsCurrentVersionExplorerAdvancedTaskbarBadges")
        .note("Native：写入 TaskbarBadges 并回读。")
        .source_hint("Explorer Advanced TaskbarBadges")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_flashing",
            "在任务栏应用上显示闪烁",
            "Show flashing on taskbar apps",
            "当应用需要注意时，在任务栏图标上显示橙色闪烁提示",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan shanshuo", "rwls")
        .aliases(&["任务栏闪烁", "TaskbarFlashing", "flashing apps"])
        .tags(&["taskbar", "notifications"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCUSoftwareMicrosoftWindowsCurrentVersionExplorerAdvancedTaskbarFlashing")
        .note("Native：写入 TaskbarFlashing 并回读。")
        .source_hint("Explorer Advanced TaskbarFlashing")
        .build(),
        ItemBuilder::new(
            "personalization.taskbar_show_desktop",
            "点击任务栏角落显示桌面",
            "Select the far corner of the taskbar to show the desktop",
            "点击任务栏最右侧细条时显示或还原桌面",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("dianji renwulan jiaoluo xianshi zhuomian", "rwlj")
        .aliases(&["显示桌面", "任务栏角落", "Show Desktop", "TaskbarSd", "far corner"])
        .tags(&["taskbar", "desktop", "quick"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarSd")
        .note("Native：写入 TaskbarSd（1=开/0=关）并回读；广播 TraySettings。")
        .source_hint("Explorer\\Advanced\\TaskbarSd")
        .build(),

        
        ItemBuilder::new(
            "personalization.taskbar_desktop_peek",
            "当我将鼠标移到任务栏角落时使用 Peek 预览桌面",
            "Use Peek to preview the desktop when I move my mouse to the Show desktop button",
            "鼠标悬停在任务栏最右侧「显示桌面」区域时预览桌面（Aero Peek）",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("peek yulan zhuomian", "peek")
        .aliases(&["桌面预览", "Aero Peek", "DisablePreviewDesktop", "Peek desktop"])
        .tags(&["taskbar", "desktop", "peek"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\DisablePreviewDesktop (0=启用 Peek)")
        .note("Native：写入 DisablePreviewDesktop（0=开 Peek / 1=关）并回读。点击角落显示桌面见 personalization.taskbar_show_desktop。")
        .source_hint("Explorer\\Advanced\\DisablePreviewDesktop")
        .build(),

ItemBuilder::new(
            "personalization.taskbar_all_displays",
            "在所有显示器上显示任务栏",
            "Show my taskbar on all displays",
            "多显示器时在每块屏幕底部显示任务栏",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("suoyou xianshiqi renwulan", "syxq")
        .aliases(&["多显示器任务栏", "MMTaskbarEnabled", "taskbar all monitors"])
        .tags(&["taskbar", "display"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\MMTaskbarEnabled")
        .note("Native：写入 MMTaskbarEnabled 并回读；单屏时此项可能无实际效果。其他显示器按钮行为见 personalization.taskbar_multi_monitor_mode。")
        .source_hint("Explorer\\Advanced\\MMTaskbarEnabled")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_multi_monitor_mode",
            "在其他任务栏上显示应用按钮",
            "When using multiple displays, show my taskbar apps on",
            "多显示器时应用按钮显示在全部任务栏、主任务栏与窗口所在任务栏，或仅窗口所在任务栏",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("qita renwulan yingyong anniu", "qtrw")
        .aliases(&["MMTaskbarMode", "other displays taskbar buttons", "多屏任务栏按钮"])
        .tags(&["taskbar", "display"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("all", "所有任务栏", "All taskbars"),
                opt("main_and_open", "主任务栏和窗口打开处的任务栏", "Main taskbar and taskbar where window is open"),
                opt("open_only", "窗口打开处的任务栏", "Taskbar where window is open"),
            ],
        }, SettingValue::String("all".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\MMTaskbarMode (0/1/2)")
        .note("Native：写入 MMTaskbarMode 并回读。需开启「在所有显示器上显示任务栏」后系统才会使用此行为。")
        .source_hint("Explorer\\Advanced\\MMTaskbarMode")
        .build(),


        ItemBuilder::new(
            "system.print_screen_snipping",
            "Print Screen 打开截图工具",
            "Print Screen opens Snipping Tool",
            "按下 Print Screen 键时打开系统截图工具（剪裁/标注）",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("print screen jietu gongju", "psjt")
        .aliases(&["截图键", "PrintScreen", "剪裁工具", "Snipping Tool", "Win+Shift+S"])
        .tags(&["system", "screenshot", "quick"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Control Panel\Keyboard\PrintScreenKeyForSnippingEnabled")
        .note("Native：写入 PrintScreenKeyForSnippingEnabled 并回读。")
        .source_hint("Control Panel Keyboard PrintScreenKeyForSnippingEnabled")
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
            "personalization.explorer_launch_to",
            "文件资源管理器打开位置",
            "File Explorer launch folder",
            "设置打开文件资源管理器时默认进入主页、此电脑或 OneDrive/手机",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("wenjian ziyuan guanliqi dakai weizhi", "wjzyg")
        .aliases(&["资源管理器打开", "此电脑", "主页", "LaunchTo", "open file explorer to", "快速访问"])
        .tags(&["explorer"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("home", "主页", "Home"),
                opt("this_pc", "此电脑", "This PC"),
                opt("onedrive", "OneDrive / 手机", "OneDrive / Mobile"),
            ],
        }, SettingValue::String("home".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\LaunchTo (1=This PC, 2=Home, 3=OneDrive/Mobile)")
        .note("Native：写入 LaunchTo 并回读；对应文件夹选项中的「打开文件资源管理器时打开」")
        .source_hint("HKCU Explorer\\Advanced\\LaunchTo")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_compact_mode",
            "文件资源管理器紧凑视图",
            "File Explorer compact view",
            "减小文件资源管理器项目间距（紧凑模式）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("wenjian ziyuan guanliqi jincou shitu", "jcs")
        .aliases(&["紧凑模式", "项目间距", "UseCompactMode", "compact view"])
        .tags(&["explorer"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\UseCompactMode")
        .note("Native：写入 UseCompactMode 并回读；已打开的资源管理器窗口可能需重新打开才完全生效。")
        .source_hint("UseCompactMode")
        .build(),
        ItemBuilder::new(
            "personalization.explorer_item_checkboxes",
            "使用复选框以选择项",
            "Use check boxes to select items",
            "在文件资源管理器中为文件和文件夹显示选择复选框",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("fuxuankuang xuanze xiang", "fxk")
        .aliases(&["项目复选框", "AutoCheckSelect", "item check boxes", "选择项"])
        .tags(&["explorer"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\AutoCheckSelect")
        .note("Native：写入 AutoCheckSelect 并回读；已打开的资源管理器窗口可能需重新打开才完全生效。预览窗格不是稳定的全局设置，本目录不收录。")
        .source_hint("Explorer\\Advanced\\AutoCheckSelect")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_1(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "personalization.explorer_show_recent",
            "快速访问显示最近使用的文件",
            "Show recently used files in Quick access",
            "在文件资源管理器快速访问中显示最近使用的文件（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("kuaisufangwen zuijin wenjian", "ksfwzj")
        .aliases(&["最近使用的文件", "ShowRecent", "quick access recent", "最近的文件"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowRecent")
        .note("Native：写入 ShowRecent 并回读。此项来自「文件夹选项」，不是设置应用主页开关。")
        .source_hint("Explorer\\Advanced\\ShowRecent")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_show_frequent",
            "快速访问显示常用文件夹",
            "Show frequently used folders in Quick access",
            "在文件资源管理器快速访问中显示常用文件夹（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("kuaisufangwen changyong wenjianjia", "ksfwcy")
        .aliases(&["常用文件夹", "ShowFrequent", "quick access frequent"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowFrequent")
        .note("Native：写入 ShowFrequent 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\ShowFrequent")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_show_office_files",
            "快速访问显示 Office.com 文件",
            "Show files from Office.com in Quick access",
            "在快速访问中显示来自 Office.com 的文件（对应文件夹选项；旧版系统可能无此键）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("kuaisufangwen office wenjian", "ksfwoffice")
        .aliases(&["Office.com", "ShowCloudFilesInQuickAccess", "云文件快速访问"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowCloudFilesInQuickAccess")
        .note("Native：写入 ShowCloudFilesInQuickAccess 并回读。缺省键按显示处理；此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\ShowCloudFilesInQuickAccess")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_separate_process",
            "在单独的进程中打开文件夹窗口",
            "Launch folder windows in a separate process",
            "每个文件夹窗口使用独立 explorer 进程（对应文件夹选项；稳定性更好但占用更高）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("dandu jincheng wenjianjia", "ddjc")
        .aliases(&["单独进程", "SeparateProcess", "separate process"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\SeparateProcess")
        .note("Native：写入 SeparateProcess 并回读。此项来自「文件夹选项」；已打开窗口可能需重新打开。")
        .source_hint("Explorer\\Advanced\\SeparateProcess")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_restore_folders",
            "登录时还原上一个文件夹窗口",
            "Restore previous folder windows at logon",
            "下次登录时重新打开注销前的文件夹窗口（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("denglu huanyuan wenjianjia", "dlhy")
        .aliases(&["还原文件夹窗口", "PersistBrowsers", "restore folders at logon"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\PersistBrowsers")
        .note("Native：写入 PersistBrowsers 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\PersistBrowsers")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_icons_only",
            "始终显示图标，从不显示缩略图",
            "Always show icons, never thumbnails",
            "以图标代替缩略图预览（对应文件夹选项；可加快含大量图片的文件夹打开）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("yizhi xianshi tubiao suoluetu", "yztb")
        .aliases(&["从不显示缩略图", "IconsOnly", "never thumbnails", "只显示图标"])
        .tags(&["explorer", "folder-options", "performance"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\IconsOnly")
        .note("Native：写入 IconsOnly 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\IconsOnly")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_thumbnail_icon",
            "在缩略图上显示文件图标",
            "Display file icon on thumbnails",
            "缩略图右下角叠显示类型图标（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("suoluetu wenjian tubiao", "slttb")
        .aliases(&["缩略图图标", "ShowTypeOverlay", "file icon on thumbnails"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowTypeOverlay")
        .note("Native：写入 ShowTypeOverlay 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\ShowTypeOverlay")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_hide_empty_drives",
            "隐藏空驱动器",
            "Hide empty drives",
            "在此电脑中隐藏没有介质的驱动器（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("yincang kong qudongqi", "yckdq")
        .aliases(&["隐藏空驱动器", "HideDrivesWithNoMedia", "hide empty drives"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\HideDrivesWithNoMedia")
        .note("Native：写入 HideDrivesWithNoMedia 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\HideDrivesWithNoMedia")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_sharing_wizard",
            "使用共享向导",
            "Use Sharing Wizard",
            "使用简单共享向导而不是高级共享属性页（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("gongxiang xiangdao", "gxxd")
        .aliases(&["共享向导", "SharingWizardOn", "sharing wizard"])
        .tags(&["explorer", "folder-options", "network"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\SharingWizardOn")
        .note("Native：写入 SharingWizardOn 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\SharingWizardOn")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_sync_provider_notifications",
            "显示同步提供程序通知",
            "Show sync provider notifications",
            "显示 OneDrive 等同步提供程序的状态通知（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("tongbu tigongchengxu tongzhi", "tbtz")
        .aliases(&["同步提供程序", "ShowSyncProviderNotifications", "OneDrive 通知"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowSyncProviderNotifications")
        .note("Native：写入 ShowSyncProviderNotifications 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\ShowSyncProviderNotifications")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_show_drive_letters",
            "显示驱动器号",
            "Show drive letters",
            "在文件资源管理器中显示驱动器号（对应文件夹选项；关闭时为从不显示）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("xianshi qudongqi hao", "xsdq")
        .aliases(&["驱动器号", "ShowDriveLettersFirst", "drive letters"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\ShowDriveLettersFirst (2=never)")
        .note("Native：开=写 0 并回读≠2；关=写 2。此项来自「文件夹选项」。")
        .source_hint("Explorer\\ShowDriveLettersFirst")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_folder_size_tip",
            "显示文件夹大小信息提示",
            "Display file size information in folder tips",
            "在文件夹鼠标悬停提示中显示大小等信息（对应文件夹选项 FolderContentsInfoTip）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("wenjianjia daxiao tishi", "wjjdx")
        .aliases(&["文件夹大小提示", "FolderContentsInfoTip", "folder tips"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\FolderContentsInfoTip")
        .note("Native：写入 FolderContentsInfoTip 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\FolderContentsInfoTip")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_nav_expand_to_current",
            "展开至当前文件夹",
            "Expand to open folder",
            "导航窗格自动展开并选中当前打开的文件夹（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("zhankai zhi dangqian wenjianjia", "zkzdq")
        .aliases(&["展开导航窗格", "NavPaneExpandToCurrentFolder", "expand to open folder"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\NavPaneExpandToCurrentFolder")
        .note("Native：写入 NavPaneExpandToCurrentFolder 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\NavPaneExpandToCurrentFolder")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_hide_protected_os",
            "隐藏受保护的操作系统文件",
            "Hide protected operating system files",
            "隐藏具有系统属性的受保护操作系统文件（对应文件夹选项；推荐保持开启）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("yincang shoubaohu caozuo xitong wenjian", "ycsbh")
        .aliases(&["受保护的操作系统文件", "ShowSuperHidden", "protected OS files"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Medium).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowSuperHidden (0=hide, 1=show)")
        .note("Native：开(隐藏)=ShowSuperHidden 0；关(显示)=1；并回读。与「显示隐藏的文件」Hidden 不同，不重复。")
        .source_hint("Explorer\\Advanced\\ShowSuperHidden")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_show_info_tip",
            "显示文件夹和桌面项的弹出说明",
            "Show pop-up description for folder and desktop items",
            "悬停时显示文件夹与桌面项的弹出说明（对应文件夹选项 ShowInfoTip）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("xianshi tanchu shuoming", "xstc")
        .aliases(&["弹出说明", "ShowInfoTip", "info tip", "tooltips"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowInfoTip")
        .note("Native：写入 ShowInfoTip 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\ShowInfoTip")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_nav_show_all_folders",
            "在导航窗格中显示所有文件夹",
            "Show all folders in navigation pane",
            "导航窗格显示完整文件夹树（对应文件夹选项 NavPaneShowAllFolders）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("daohang chuangge xianshi suoyou wenjianjia", "dhcg")
        .aliases(&["显示所有文件夹", "NavPaneShowAllFolders", "show all folders"])
        .tags(&["explorer", "folder-options", "navigation"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\NavPaneShowAllFolders")
        .note("Native：写入 NavPaneShowAllFolders 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\NavPaneShowAllFolders")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_nav_show_libraries",
            "在导航窗格中显示库",
            "Show libraries in navigation pane",
            "在导航窗格中显示「库」（对应文件夹选项 NavPaneShowLibraries）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("daohang chuangge xianshi ku", "dhku")
        .aliases(&["显示库", "NavPaneShowLibraries", "libraries"])
        .tags(&["explorer", "folder-options", "navigation"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\NavPaneShowLibraries")
        .note("Native：写入 NavPaneShowLibraries 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\NavPaneShowLibraries")
        .build(),





        
        ItemBuilder::new(
            "personalization.explorer_full_path_title",
            "在标题栏中显示完整路径",
            "Display the full path in the title bar",
            "资源管理器窗口标题显示完整文件夹路径（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("biaoti lan xianshi wanquan lujing", "btlj")
        .aliases(&["完整路径", "标题栏路径", "FullPath", "full path in title bar"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\CabinetState\FullPath")
        .note("Native：写入 CabinetState\\FullPath 并回读。此项来自「文件夹选项」；资源管理器可能需重开窗口后完全生效。")
        .source_hint("Explorer\\CabinetState\\FullPath")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_show_comp_color",
            "用颜色显示加密或压缩的 NTFS 文件",
            "Show encrypted or compressed NTFS files in color",
            "加密或压缩的 NTFS 文件与文件夹用彩色显示名称（对应文件夹选项）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("yanse xianshi jiami yasuo wenjian", "ysjm")
        .aliases(&["压缩文件颜色", "加密文件颜色", "ShowCompColor", "NTFS color"])
        .tags(&["explorer", "folder-options"])
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowCompColor")
        .note("Native：写入 ShowCompColor 并回读。此项来自「文件夹选项」。")
        .source_hint("Explorer\\Advanced\\ShowCompColor")
        .build(),

ItemBuilder::new(
            "personalization.window_animations",
            "窗口动画效果",
            "Window Animation Effects",
            "开启或关闭最小化/最大化与切换窗口时的平滑动画，关闭可提升低配机响应速度",
            Accessibility, "视觉效果", "Visual effects",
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
            "桌面背景路径",
            "Desktop wallpaper path",
            "应用内设置桌面壁纸图片路径（写入桌面 Wallpaper 并广播刷新；幻灯片/聚焦请用系统页补充）",
            Personalization, "背景", "Background",
        )
        .pinyin("zhuomian beijing bizhi", "zmbj")
        .aliases(&["壁纸", "换壁纸", "wallpaper", "background", "桌面背景"])
        .tags(&["personalization", "quick"])
        .uri("ms-settings:personalization-background")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Text { placeholder: r"C:\Pictures\wallpaper.jpg".into() }, SettingValue::String(String::new()))
        .hint(r"HKCU\Control Panel\Desktop\Wallpaper + SystemParametersInfoW(SPI_SETDESKWALLPAPER)")
        .note("应用内可设静态壁纸路径；Windows 聚焦/幻灯片复杂源仍可通过 ms-settings 补充")
        .build(),


        ItemBuilder::new(
            "personalization.wallpaper_fit",
            "桌面背景适应方式",
            "Desktop background fit",
            "选择桌面背景图片的填充、适应、拉伸、平铺、居中或跨区显示方式",
            Personalization, "背景", "Background",
        )
        .pinyin("zhuomian beijing shiying fangshi", "zmbj")
        .aliases(&["壁纸适应", "填充", "拉伸", "平铺", "WallpaperStyle", "background fit", "Fill Fit Stretch Tile Center Span"])
        .tags(&["personalization", "wallpaper"])
        .uri("ms-settings:personalization-background")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("fill", "填充", "Fill"),
                opt("fit", "适应", "Fit"),
                opt("stretch", "拉伸", "Stretch"),
                opt("tile", "平铺", "Tile"),
                opt("center", "居中", "Center"),
                opt("span", "跨区", "Span"),
            ],
        }, SettingValue::String("fill".into()))
        .hint(r"HKCU\Control Panel\Desktop\WallpaperStyle + TileWallpaper (+ SPI_SETDESKWALLPAPER 刷新)")
        .note("Native：写入 WallpaperStyle/TileWallpaper 并回读；刷新当前壁纸路径。不改变图片文件本身。")
        .source_hint("WallpaperStyle/TileWallpaper")
        .build(),



        ItemBuilder::new(
            "personalization.background_type",
            "桌面背景类型",
            "Desktop background type",
            "图片 / 纯色 / 幻灯片 / Windows 聚焦（Explorer Wallpapers BackgroundType）",
            Personalization, "背景", "Background",
        )
        .pinyin("zhuomian beijing leixing", "zmbj")
        .aliases(&["背景类型", "BackgroundType", "slideshow", "Windows 聚焦", "纯色背景", "Spotlight"])
        .tags(&["personalization", "wallpaper"])
        .uri("ms-settings:personalization-background")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("picture", "图片", "Picture"),
                opt("solid", "纯色", "Solid color"),
                opt("slideshow", "幻灯片", "Slideshow"),
                opt("spotlight", "Windows 聚焦", "Windows Spotlight"),
            ],
        }, SettingValue::String("picture".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers\BackgroundType (+ DesktopSpotlight EnabledState)")
        .note("Native：写入 BackgroundType（0/1/2/3）并同步 DesktopSpotlight EnabledState，再回读 BackgroundType。幻灯片还需已配置相册；纯色还需已选颜色；本项不改图片文件。")
        .source_hint("Explorer\\Wallpapers\\BackgroundType")
        .build(),

        ItemBuilder::new(
            "personalization.background_slideshow_interval",
            "桌面背景幻灯片间隔",
            "Desktop slideshow interval",
            "幻灯片切换间隔（Control Panel\\Personalization\\Desktop Slideshow\\Interval，毫秒）",
            Personalization, "背景", "Background",
        )
        .pinyin("zhuomian beijing huandengpian jiange", "zmbj")
        .aliases(&["幻灯片间隔", "Desktop Slideshow Interval", "slideshow interval"])
        .tags(&["personalization", "wallpaper"])
        .uri("ms-settings:personalization-background")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("1m", "1 分钟", "1 minute"),
                opt("10m", "10 分钟", "10 minutes"),
                opt("30m", "30 分钟", "30 minutes"),
                opt("1h", "1 小时", "1 hour"),
                opt("6h", "6 小时", "6 hours"),
                opt("1d", "1 天", "1 day"),
            ],
        }, SettingValue::String("10m".into()))
        .hint(r"HKCU\Control Panel\Personalization\Desktop Slideshow\Interval")
        .note("Native：写入 Interval（毫秒）并回读。仅在背景类型为幻灯片时影响切换节奏。")
        .source_hint("Desktop Slideshow\\Interval")
        .build(),

        ItemBuilder::new(
            "personalization.background_slideshow_shuffle",
            "桌面背景幻灯片随机播放",
            "Shuffle desktop slideshow",
            "幻灯片是否随机顺序切换（Desktop Slideshow\\Shuffle）",
            Personalization, "背景", "Background",
        )
        .pinyin("zhuomian beijing huandengpian suiji", "zmbj")
        .aliases(&["幻灯片随机", "Shuffle", "slideshow shuffle"])
        .tags(&["personalization", "wallpaper"])
        .uri("ms-settings:personalization-background")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Control Panel\Personalization\Desktop Slideshow\Shuffle")
        .note("Native：写入 Shuffle（非零=开）并回读。仅在背景类型为幻灯片时影响顺序。")
        .source_hint(r"Desktop Slideshow\Shuffle")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_2(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "personalization.background_solid_color",
            "桌面纯色背景颜色",
            "Desktop solid background color",
            "纯色桌面背景的 RGB（Control Panel\\Colors\\Background，格式「R G B」）",
            Personalization, "背景", "Background",
        )
        .pinyin("zhuomian chunse beijing yanse", "zmbj")
        .aliases(&["纯色背景", "Background color", "桌面颜色", "solid color"])
        .tags(&["personalization", "wallpaper"])
        .uri("ms-settings:personalization-background")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Text { placeholder: "0 0 0".into() }, SettingValue::String("0 0 0".into()))
        .hint(r"HKCU\Control Panel\Colors\Background")
        .note("Native：只写入 Colors\\Background 并回读，不改 BackgroundType / DesktopSpotlight。要切到纯色模式请另用 personalization.background_type。完整桌面刷新可能需注销或设置页切换。")
        .source_hint(r"Control Panel\Colors\Background")
        .build(),


        ItemBuilder::new(
            "personalization.lockscreen_uri",
            "锁屏壁纸路径",
            "Lock screen image path",
            "应用内设置锁屏图片路径（PersonalizationCSP；需管理员时会提示）",
            Personalization, "锁屏界面", "Lock screen",
        )
        .pinyin("suoping jiemian", "spjm")
        .aliases(&["锁屏", "lock screen", "锁屏壁纸"])
        .tags(&["personalization"])
        .uri("ms-settings:lockscreen")
        .status(Native).risk(Medium).perm(Admin)
        .control(SettingControl::Text { placeholder: r"C:\Pictures\lockscreen.jpg".into() }, SettingValue::String(String::new()))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP\LockScreenImagePath")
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
            "system.storage_sense_schedule",
            "存储感知运行频率",
            "Storage Sense run frequency",
            "设置存储感知每天、每周、每月运行，或仅在磁盘空间不足时运行",
            System, "存储", "Storage",
        )
        .pinyin("cunchu ganzhi yunxing pinlu", "ccgzpl")
        .aliases(&["存储感知频率", "自动清理频率", "Storage Sense schedule", "StoragePolicy 204"])
        .tags(&["storage", "clean"])
        .uri("ms-settings:storagesense")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("during_low_disk", "磁盘空间不足时", "During low free disk space"),
                opt("daily", "每天", "Every day"),
                opt("weekly", "每周", "Every week"),
                opt("monthly", "每月", "Every month"),
            ],
        }, SettingValue::String("during_low_disk".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy\204 (0/1/7/30)")
        .note("Native：写入 StoragePolicy\\204 并回读。总开关见 system.storage_sense。")
        .source_hint("StoragePolicy\\204")
        .build(),

        ItemBuilder::new(
            "system.storage_sense_temp_files",
            "存储感知删除临时文件",
            "Storage Sense delete temporary files",
            "允许存储感知删除应用不再使用的临时文件",
            System, "存储", "Storage",
        )
        .pinyin("cunchu ganzhi shanchu linshi wenjian", "ccgzls")
        .aliases(&["清理临时文件", "删临时文件", "Storage Sense temp", "StoragePolicy 04"])
        .tags(&["storage", "clean"])
        .uri("ms-settings:storagesense")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy\04")
        .note("Native：写入 StoragePolicy\\04 并回读。不会在应用内立即删除文件。")
        .source_hint("StoragePolicy\\04")
        .build(),

        ItemBuilder::new(
            "system.storage_sense_recycle_bin",
            "存储感知清空回收站旧文件",
            "Storage Sense empty Recycle Bin",
            "允许存储感知删除回收站中超过保留期限的文件",
            System, "存储", "Storage",
        )
        .pinyin("cunchu ganzhi huishouzhan", "ccgzhsz")
        .aliases(&["回收站清理", "清空回收站", "Storage Sense recycle", "StoragePolicy 08"])
        .tags(&["storage", "clean"])
        .uri("ms-settings:storagesense")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy\08")
        .note("Native：写入 StoragePolicy\\08 并回读。保留天数仍由系统存储感知页其他策略决定。")
        .source_hint("StoragePolicy\\08")
        .build(),
        ItemBuilder::new(
            "system.storage_sense_recycle_days",
            "存储感知回收站保留天数",
            "Storage Sense Recycle Bin age",
            "回收站文件超过多少天后可被存储感知清理（需开启回收站清理）",
            System, "存储", "Storage",
        )
        .pinyin("cunchu ganzhi huishouzhan tianshu", "hszts")
        .aliases(&["回收站天数", "StoragePolicy 256", "recycle bin days"])
        .tags(&["storage", "clean"])
        .uri("ms-settings:storagesense")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("1", "1 天", "1 day"),
                opt("14", "14 天", "14 days"),
                opt("30", "30 天", "30 days"),
                opt("60", "60 天", "60 days"),
            ],
        }, SettingValue::String("30".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy\256")
        .note("Native：写入 StoragePolicy\\256 并回读。总开关见 system.storage_sense_recycle_bin。")
        .source_hint("StoragePolicy\\256")
        .build(),


        ItemBuilder::new(
            "system.storage_sense_downloads",
            "存储感知清理下载文件夹旧文件",
            "Storage Sense clean Downloads",
            "允许存储感知删除下载文件夹中超过保留期限的文件",
            System, "存储", "Storage",
        )
        .pinyin("cunchu ganzhi xiazai wenjianjia", "ccgzxz")
        .aliases(&["下载文件夹清理", "清理下载", "Storage Sense downloads", "StoragePolicy 32"])
        .tags(&["storage", "clean"])
        .uri("ms-settings:storagesense")
        .status(Native).risk(Medium).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy\32")
        .note("Native：写入 StoragePolicy\\32 并回读。不会在应用内立即删除下载文件。")
        .source_hint("StoragePolicy\\32")
        .build(),
        ItemBuilder::new(
            "system.storage_sense_downloads_days",
            "存储感知下载文件夹保留天数",
            "Storage Sense Downloads age",
            "下载文件夹文件超过多少天后可被存储感知清理（需开启下载清理）",
            System, "存储", "Storage",
        )
        .pinyin("cunchu ganzhi xiazai tianshu", "xzts")
        .aliases(&["下载天数", "StoragePolicy 512", "downloads days"])
        .tags(&["storage", "clean"])
        .uri("ms-settings:storagesense")
        .status(Native).risk(Medium).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("never", "从不", "Never"),
                opt("1", "1 天", "1 day"),
                opt("14", "14 天", "14 days"),
                opt("30", "30 天", "30 days"),
                opt("60", "60 天", "60 days"),
            ],
        }, SettingValue::String("never".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy\512 (0=never)")
        .note("Native：写入 StoragePolicy\\512 并回读（0=从不）。总开关见 system.storage_sense_downloads。")
        .source_hint("StoragePolicy\\512")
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
            "system.notifications_sound",
            "通知到达时播放声音",
            "Play a sound when a notification arrives",
            "开启或关闭所有通知发送者的提示音",
            System, "通知", "Notifications",
        )
        .pinyin("tongzhi daoda bofang shengyin", "tzsy")
        .aliases(&["通知声音", "提示音", "notification sound", "ALLOW_NOTIFICATION_SOUND"])
        .tags(&["notifications", "sound"])
        .uri("ms-settings:notifications")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND")
        .note("Native：写入 NOC_GLOBAL_SETTING_ALLOW_NOTIFICATION_SOUND 并回读。锁屏横幅见 system.notifications_settings；总开关见 system.notifications_toast。")
        .source_hint("Notifications\\Settings\\ALLOW_NOTIFICATION_SOUND")
        .build(),

        ItemBuilder::new(
            "system.notifications_lock_critical",
            "在锁定屏幕上显示提醒和传入的 VoIP 呼叫",
            "Show reminders and incoming VoIP calls on the lock screen",
            "锁定时是否显示提醒与 VoIP 等关键通知（ALLOW_CRITICAL_TOASTS_ABOVE_LOCK）",
            System, "通知", "Notifications",
        )
        .pinyin("suoding pingmu tixing voip", "sdpm")
        .aliases(&["锁屏提醒", "VoIP", "ALLOW_CRITICAL_TOASTS_ABOVE_LOCK", "reminders lock screen"])
        .tags(&["notifications", "lockscreen"])
        .uri("ms-settings:notifications")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\NOC_GLOBAL_SETTING_ALLOW_CRITICAL_TOASTS_ABOVE_LOCK")
        .note("Native：写入 ALLOW_CRITICAL_TOASTS_ABOVE_LOCK 并回读。普通锁屏通知见 system.notifications_settings。")
        .source_hint(r"Notifications\Settings\ALLOW_CRITICAL_TOASTS_ABOVE_LOCK")
        .build(),



        
        ItemBuilder::new(
            "system.windows_welcome_experience",
            "更新后显示 Windows 欢迎体验",
            "Show the Windows welcome experience after updates",
            "登录后显示新功能与建议内容的欢迎体验（可关闭以减少打扰）",
            System, "通知", "Notifications",
        )
        .pinyin("windows huanying tiyan", "hyty")
        .aliases(&["欢迎体验", "SoftLandingEnabled", "welcome experience", "更新后提示"])
        .tags(&["notifications", "privacy", "no-ads", "quick"])
        .uri("ms-settings:notifications")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SoftLandingEnabled")
        .note("Native：写入 SoftLandingEnabled 并回读。对应系统「通知」中的欢迎体验开关。")
        .source_hint("ContentDeliveryManager\\SoftLandingEnabled")
        .build(),


        ItemBuilder::new(
            "system.tips_and_suggestions",
            "使用 Windows 时获取提示和建议",
            "Get tips and suggestions when using Windows",
            "在通知中显示 Windows 使用提示、技巧与建议（可关闭以减少打扰）",
            System, "通知", "Notifications",
        )
        .pinyin("tishi he jianyi tips", "tsjy")
        .aliases(&["使用提示", "技巧建议", "tips and suggestions", "SubscribedContent-338389Enabled", "获取提示"])
        .tags(&["notifications", "privacy", "no-ads", "quick"])
        .uri("ms-settings:notifications")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-338389Enabled")
        .note("Native：写入 SubscribedContent-338389Enabled 并回读。对应系统「通知」中的使用提示开关。")
        .source_hint("ContentDeliveryManager\\SubscribedContent-338389Enabled")
        .build(),

        ItemBuilder::new(
            "system.setup_suggestions",
            "建议完成设备设置的方式",
            "Suggest ways to finish setting up my device",
            "关闭「建议完成设备设置」推销（Scoobe）",
            System, "通知", "Notifications",
        )
        .pinyin("shebei shezhi jianyi scoobe", "sbsz")
        .aliases(&["完成设置", "Scoobe", "setup suggestions", "设备设置建议"])
        .tags(&["notifications", "privacy", "no-ads"])
        .uri("ms-settings:notifications")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\UserProfileEngagement\ScoobeSystemSettingEnabled")
        .note("Native：写入 ScoobeSystemSettingEnabled 并回读。")
        .source_hint("UserProfileEngagement\\ScoobeSystemSettingEnabled")
        .build(),

        ItemBuilder::new(
            "privacy.silent_app_install",
            "自动安装建议的应用",
            "Automatically install suggested apps",
            "关闭静默安装建议应用（减少推销应用）",
            PrivacyAndSecurity, "常规", "General",
        )
        .pinyin("zidong anzhuang jianyi yingyong", "zdaz")
        .aliases(&["静默安装", "建议应用", "SilentInstalledAppsEnabled", "suggested apps"])
        .tags(&["privacy", "no-ads", "quick"])
        .uri("ms-settings:privacy-general")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SilentInstalledAppsEnabled")
        .note("Native：写入 SilentInstalledAppsEnabled 并回读。")
        .source_hint("ContentDeliveryManager\\SilentInstalledAppsEnabled")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_chat",
            "任务栏聊天按钮",
            "Taskbar chat button",
            "显示或隐藏任务栏上的聊天（Teams）按钮。较新的 Windows 11 版本可能已移除该入口，注册表仍可回读。",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan liaotian chat", "rwllt")
        .aliases(&["聊天按钮", "Teams 聊天", "TaskbarMn", "taskbar chat", "ChatIcon"])
        .tags(&["taskbar"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarMn")
        .note("Native：写入 TaskbarMn 并回读。若系统已移除聊天 UI，开关仍反映注册表值，界面可能无按钮。")
        .source_hint("Explorer\\Advanced\\TaskbarMn")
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
            "system.shake_minimize",
            "摇动标题栏最小化其他窗口",
            "Title bar window shake",
            "抓住窗口标题栏摇动时，最小化或还原其他窗口（Aero Shake）",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("yaodong biaotilan zuixiaohua", "ydbt")
        .aliases(&["标题栏窗口抖动", "Aero Shake", "DisallowShaking", "title bar window shake"])
        .tags(&["multitasking"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\DisallowShaking (0=允许/开启, 1=禁止)")
        .note("Native：开关取反 DisallowShaking 并回读。")
        .source_hint("Explorer\\Advanced\\DisallowShaking")
        .build(),

        ItemBuilder::new(
            "system.snap_layouts_flyout",
            "将鼠标悬停在窗口的最大化按钮上时显示贴靠布局",
            "Show snap layouts when hovering maximize",
            "悬停最大化按钮时显示 Windows 11 贴靠布局浮出层",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("tiekao buju fuchu zuidahua", "tkbj")
        .aliases(&["贴靠布局", "Snap Layouts", "EnableSnapAssistFlyout", "snap flyout"])
        .tags(&["multitasking"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\EnableSnapAssistFlyout")
        .note("Native：写入 EnableSnapAssistFlyout 并回读。窗口贴靠总开关见 system.snap_assist。")
        .source_hint("Explorer\\Advanced\\EnableSnapAssistFlyout")
        .build(),
        ItemBuilder::new(
            "system.snap_suggest",
            "贴靠窗口时建议我可以在旁边贴靠的内容",
            "When I snap a window, suggest what I can snap next to it",
            "贴靠一个窗口后，显示可并排贴靠的其他窗口建议",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("tiekao jianyi pangbian", "tkjy")
        .aliases(&["SnapAssist", "贴靠建议", "snap suggestions"])
        .tags(&["multitasking"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\SnapAssist")
        .note("Native：写入 SnapAssist 并回读。窗口贴靠总开关见 system.snap_assist（WindowArrangementActive）。")
        .source_hint("Explorer\\Advanced\\SnapAssist")
        .build(),

        ItemBuilder::new(
            "system.snap_layouts_drag_top",
            "将窗口拖到屏幕顶部时显示贴靠布局",
            "Show snap layouts when I drag a window to the top of my screen",
            "拖动窗口到屏幕上边缘时显示 Windows 11 贴靠布局条",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("tuodong dingbu tiekao buju", "tddb")
        .aliases(&["EnableSnapBar", "顶部贴靠布局", "snap bar", "drag to top"])
        .tags(&["multitasking"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\EnableSnapBar")
        .note("Native：写入 EnableSnapBar 并回读。悬停最大化按钮的贴靠布局见 system.snap_layouts_flyout。")
        .source_hint("Explorer\\Advanced\\EnableSnapBar")
        .build(),

        ItemBuilder::new(
            "system.snap_joint_resize",
            "调整贴靠窗口大小时同时调整相邻贴靠窗口的大小",
            "When I resize a snapped window, simultaneously resize any adjacent snapped window",
            "拖动贴靠窗口分界时，相邻已贴靠窗口一起改变大小",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("tiekao lianhe tiaozheng daxiao", "tklh")
        .aliases(&["JointResize", "同时调整相邻窗口", "joint resize"])
        .tags(&["multitasking"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\JointResize")
        .note("Native：写入 JointResize 并回读。")
        .source_hint("Explorer\\Advanced\\JointResize")
        .build(),


        ItemBuilder::new(
            "system.virtual_desktop_taskbar",
            "任务栏上显示打开的窗口（虚拟桌面）",
            "On the taskbar, show windows that are open on",
            "在任务栏上显示所有虚拟桌面的窗口，或仅当前桌面的窗口",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("xuni zhuomian renwulan chuangkou", "xnzm")
        .aliases(&["虚拟桌面任务栏", "VirtualDesktopTaskbarFilter", "taskbar all desktops"])
        .tags(&["multitasking", "virtual-desktop"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("all", "所有桌面", "All desktops"),
                opt("current", "仅我正在使用的桌面", "Only the desktop I'm using"),
            ],
        }, SettingValue::String("current".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\VirtualDesktopTaskbarFilter (0=all,1=current)")
        .note("Native：写入 VirtualDesktopTaskbarFilter 并回读。资源管理器可能需重启后完全生效。")
        .source_hint("Explorer\\Advanced\\VirtualDesktopTaskbarFilter")
        .build(),


    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_3(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "system.virtual_desktop_alttab",
            "按下 Alt+Tab 时显示窗口（虚拟桌面）",
            "Show windows from when I press Alt+Tab",
            "Alt+Tab 显示所有虚拟桌面的窗口，或仅当前桌面的窗口",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("xuni zhuomian alttab chuangkou", "xnzm")
        .aliases(&["虚拟桌面 Alt+Tab", "VirtualDesktopAltTabFilter", "Alt+Tab all desktops"])
        .tags(&["multitasking", "virtual-desktop"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("all", "所有桌面", "All desktops"),
                opt("current", "仅我正在使用的桌面", "Only the desktop I'm using"),
            ],
        }, SettingValue::String("current".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\VirtualDesktopAltTabFilter (0=all,1=current)")
        .note("Native：写入 VirtualDesktopAltTabFilter 并回读。")
        .source_hint("Explorer\\Advanced\\VirtualDesktopAltTabFilter")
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
            "应用内读取并切换主显示器已列出的分辨率/刷新率，并探测 HDR；多屏主显示器见 system.display_topology；缩放见 system.display_scale",
            System, "显示", "Display",
        )
        .pinyin("xianshiqi fenbianlv shuaxinlv hdr", "xsq")
        .aliases(&["屏幕", "分辨率", "刷新率", "165Hz", "缩放", "HDR", "display"])
        .uri("ms-settings:display")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Select {
            options: vec![
                opt("keep", "保持当前显示模式", "Keep current mode"),
                opt("1920x1080@60", "1920×1080 @ 60Hz", "1920x1080@60"),
                opt("1920x1080@144", "1920×1080 @ 144Hz", "1920x1080@144"),
                opt("2560x1440@144", "2560×1440 @ 144Hz", "2560x1440@144"),
                opt("2560x1600@165", "2560×1600 @ 165Hz", "2560x1600@165"),
                opt("3840x2160@60", "3840×2160 @ 60Hz", "3840x2160@60"),
            ],
        }, SettingValue::String("keep".into()))
        .hint(r"EnumDisplaySettingsW / ChangeDisplaySettingsExW / EnumDisplayDevicesW / DisplayConfigGetDeviceInfo(HDR)")
        .note("应用内读取主显示器模式与多显示器枚举，并可切换已列出的分辨率/刷新率；HDR 支持/启用状态经 DisplayConfig 查询")
        .source_hint("Display API + monitor enum")
        .build(),

        ItemBuilder::new(
            "system.sound_uri",
            "声音输出、输入与混音器",
            "Sound Output, Input & Mixer",
            "应用内调节主输出音量（waveOut）；按应用混音见 system.sound_volume_mixer；设备/高级属性见 system.sound_endpoints",
            System, "声音", "Sound",
        )
        .pinyin("shengyin yinliang maikefeng erji", "syyl")
        .aliases(&["音量", "耳机", "麦克风", "扬声器", "sound", "audio"])
        .uri("ms-settings:sound")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Range { min: 0, max: 100, step: 1, unit: "%".to_string() }, SettingValue::Int(50))
        .hint(r"waveOutGetVolume / waveOutSetVolume; device list in sound_advanced")
        .note("应用内调节主音量（waveOut）；设备列表见声音高级项摘要。默认端点切换需 Core Audio COM，未完成前会明确报错")
        .source_hint("WinMM master volume")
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
        .control(SettingControl::ReadOnly, SettingValue::String("about: probing".into()))
        .hint("sysinfo::System + HKLM CurrentVersion (ProductName/DisplayVersion/CurrentBuild)")
        .note("ReadOnly：应用内只读主机名、版本、CPU、内存与运行时间；重命名见「设备名称」")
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
            "devices.mouse_horizontal_scroll",
            "鼠标水平滚动字符数",
            "Mouse horizontal scroll characters",
            "倾斜滚轮时每次滚动的字符数（0=关闭水平滚动；WheelScrollChars）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("shubiao shuiping gundong", "sbspgd")
        .aliases(&["水平滚轮", "WheelScrollChars", "horizontal scroll", "倾斜滚轮"])
        .tags(&["input", "mouse"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 0, max: 20, step: 1, unit: "字符".into() }, SettingValue::Int(3))
        .hint(r"HKCU\Control Panel\Desktop\WheelScrollChars")
        .note("Native：写入 WheelScrollChars（REG_SZ）并回读。设备/驱动未发送 WM_MOUSEHWHEEL 时本项无效。")
        .source_hint(r"Desktop\WheelScrollChars")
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
            "devices.mouse_primary_button",
            "鼠标主要按钮",
            "Mouse primary button",
            "选择鼠标左键或右键作为主要按钮（惯用左手时通常选右键）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("shubiao zhuyao anniu", "sbzy")
        .aliases(&["左手鼠标", "交换鼠标按钮", "SwapMouseButtons", "primary button", "right handed"])
        .tags(&["input", "mouse"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("left", "左键（惯用右手）", "Left (right-handed)"),
                opt("right", "右键（惯用左手）", "Right (left-handed)"),
            ],
        }, SettingValue::String("left".into()))
        .hint(r"HKCU\Control Panel\Mouse\SwapMouseButtons + SystemParametersInfoW(SPI_SETMOUSEBUTTONSWAP)")
        .note("Native：写入 SwapMouseButtons 并用 SPI 立即生效，再回读注册表。")
        .source_hint("SwapMouseButtons")
        .build(),
        ItemBuilder::new(
            "devices.mouse_double_click_speed",
            "鼠标双击速度",
            "Mouse double-click speed",
            "调整判定为双击的两次点击最大间隔（毫秒）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("shubiao shuangji sudu", "sbsj")
        .aliases(&["双击速度", "DoubleClickSpeed", "double click speed"])
        .tags(&["input", "mouse"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 200, max: 900, step: 50, unit: "ms".to_string() }, SettingValue::Int(500))
        .hint(r"HKCU\Control Panel\Mouse\DoubleClickSpeed + SystemParametersInfoW(SPI_SETDOUBLECLICKTIME)")
        .note("Native：写入 DoubleClickSpeed 并用 SPI_SETDOUBLECLICKTIME 立即生效，再回读注册表。")
        .source_hint("DoubleClickSpeed")
        .build(),

        ItemBuilder::new(
            "devices.cursor_blink_rate",
            "光标闪烁速度",
            "Cursor blink rate",
            "文本插入点（光标）闪烁快慢；可选关闭闪烁",
            BluetoothAndDevices, "键盘", "Keyboard",
        )
        .pinyin("guangbiao shanshuo sudu", "gbss")
        .aliases(&["插入点闪烁", "CursorBlinkRate", "caret blink", "光标闪烁"])
        .tags(&["input", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("none", "不闪烁", "None"),
                opt("slow", "慢", "Slow"),
                opt("medium", "中", "Medium"),
                opt("fast", "快", "Fast"),
            ],
        }, SettingValue::String("medium".into()))
        .hint(r"HKCU\Control Panel\Desktop\CursorBlinkRate + SystemParametersInfoW(SPI_SETCARETBLINKTIME)")
        .note("Native：写入 CursorBlinkRate（-1=不闪烁）并用 SPI 立即生效，再回读。")
        .source_hint("CursorBlinkRate")
        .build(),


        ItemBuilder::new(
            "devices.mouse_pointer_trails",
            "显示指针轨迹",
            "Display pointer trails",
            "移动鼠标时显示指针轨迹（可关/短/长）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("xianshi zhizhen guiji", "xszz")
        .aliases(&["鼠标轨迹", "指针轨迹", "MouseTrails", "pointer trails"])
        .tags(&["input", "mouse", "accessibility"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("off", "关闭", "Off"),
                opt("short", "短", "Short"),
                opt("long", "长", "Long"),
            ],
        }, SettingValue::String("off".into()))
        .hint(r"HKCU\Control Panel\Mouse\MouseTrails + SystemParametersInfoW(SPI_SETMOUSETRAILS)")
        .note("Native：写入 MouseTrails（0/4/7）并用 SPI 立即生效，再回读。")
        .source_hint("MouseTrails")
        .build(),


        ItemBuilder::new(
            "devices.mouse_hide_while_typing",
            "键入时隐藏指针",
            "Hide pointer while typing",
            "在键盘输入时暂时隐藏鼠标指针",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("jianru yincong zhizhen", "jryc")
        .aliases(&["键入隐藏指针", "MouseVanish", "hide pointer while typing"])
        .tags(&["input", "mouse"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Control Panel\Mouse\MouseVanish + SystemParametersInfoW(SPI_SETMOUSEVANISH)")
        .note("Native：写入 MouseVanish 并用 SPI 立即生效，再回读。")
        .source_hint("MouseVanish")
        .build(),

        ItemBuilder::new(
            "devices.mouse_snap_to_default_button",
            "自动将指针移动到对话框中的默认按钮",
            "Automatically move pointer to the default button in a dialog box",
            "打开对话框时鼠标指针自动吸附到默认按钮（SPI_SETSNAPTODEFBUTTON）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("zidong yidong zhizhen moren anniu", "zdydzz")
        .aliases(&["鼠标自动吸附", "默认按钮", "SnapToDefaultButton", "snap to default button"])
        .tags(&["input", "mouse"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SystemParametersInfoW(SPI_GETSNAPTODEFBUTTON 0x005F / SPI_SETSNAPTODEFBUTTON 0x0060)")
        .note("Native：通过 SystemParametersInfoW(SPI_SETSNAPTODEFBUTTON) 写入并持久化到用户配置，再用 SPI_GETSNAPTODEFBUTTON 回读。")
        .source_hint("SPI_SETSNAPTODEFBUTTON")
        .build(),


        ItemBuilder::new(
            "devices.mouse_pointer_sonar",
            "按 Ctrl 键时显示指针位置",
            "Show location of pointer when I press the CTRL key",
            "按下 Ctrl 时以动画标出鼠标指针位置（鼠标定位）",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("ctrl xianshi zhizhen weizhi", "ctrl")
        .aliases(&["鼠标定位", "指针位置", "MouseSonar", "show pointer location", "Ctrl key pointer"])
        .tags(&["input", "mouse", "accessibility"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SystemParametersInfoW(SPI_SETMOUSESONAR / SPI_GETMOUSESONAR)；权威路径，不手改 UserPreferencesMask 位域")
        .note("Native：用 SPI_GET/SETMOUSESONAR 读写并回读。不直接编辑 UserPreferencesMask。")
        .source_hint("SPI_MOUSESONAR")
        .build(),





        
        ItemBuilder::new(
            "devices.mouse_scroll_inactive_windows",
            "将鼠标悬停在非活动窗口上时滚动",
            "Scroll inactive windows when I hover over them",
            "鼠标悬停在未激活窗口上时，滚轮可滚动该窗口内容",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("xuanting feihuodong chuangkou gundong", "xtgd")
        .aliases(&["滚动非活动窗口", "MouseWheelRouting", "scroll inactive windows"])
        .tags(&["mouse", "input", "quick"])
        .uri("ms-settings:mousetouchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Control Panel\Desktop\MouseWheelRouting (2=开, 1=关)")
        .note("Native：写入 MouseWheelRouting（2=开/1=关）并回读。")
        .source_hint("Control Panel\\Desktop\\MouseWheelRouting")
        .build(),

ItemBuilder::new(
            "devices.keyboard_repeat_delay",
            "键盘重复延迟",
            "Keyboard repeat delay",
            "按住按键后开始重复输入前的等待时间",
            BluetoothAndDevices, "键盘", "Keyboard",
        )
        .pinyin("jianpan chongfu yanchi", "jpcf")
        .aliases(&["按键重复延迟", "KeyboardDelay", "character repeat delay"])
        .tags(&["input", "keyboard"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("0", "短", "Short"),
                opt("1", "中等", "Medium"),
                opt("2", "长", "Long"),
                opt("3", "更长", "Longer"),
            ],
        }, SettingValue::String("1".into()))
        .hint(r"HKCU\Control Panel\Keyboard\KeyboardDelay + SystemParametersInfoW(SPI_SETKEYBOARDDELAY)")
        .note("Native：写入 KeyboardDelay(0-3) 并用 SPI 立即生效，再回读。")
        .source_hint("KeyboardDelay")
        .build(),
        ItemBuilder::new(
            "devices.keyboard_repeat_rate",
            "键盘重复速率",
            "Keyboard repeat rate",
            "按住按键后字符重复的速度",
            BluetoothAndDevices, "键盘", "Keyboard",
        )
        .pinyin("jianpan chongfu sulv", "jpcs")
        .aliases(&["按键重复速度", "KeyboardSpeed", "character repeat rate"])
        .tags(&["input", "keyboard"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("slow", "慢", "Slow"),
                opt("medium", "中等", "Medium"),
                opt("fast", "快", "Fast"),
            ],
        }, SettingValue::String("medium".into()))
        .hint(r"HKCU\Control Panel\Keyboard\KeyboardSpeed + SystemParametersInfoW(SPI_SETKEYBOARDSPEED)")
        .note("Native：写入 KeyboardSpeed（映射慢=10 / 中=20 / 快=31）并用 SPI 立即生效，再回读映射。")
        .source_hint("KeyboardSpeed")
        .build(),



        
        ItemBuilder::new(
            "devices.numlock_on_startup",
            "启动时打开 Num Lock",
            "Turn on Num Lock at startup",
            "登录后默认开启数字锁定键（下次登录生效）",
            BluetoothAndDevices, "键盘", "Keyboard",
        )
        .pinyin("qidong num lock", "numlock")
        .aliases(&["NumLock", "数字锁定", "InitialKeyboardIndicators", "num lock at startup"])
        .tags(&["keyboard", "input"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Control Panel\Keyboard\InitialKeyboardIndicators (2=开 NumLock)")
        .note("Native：写入 InitialKeyboardIndicators（2=开 / 0=关）并回读。通常下次登录后生效。")
        .source_hint("Control Panel\\Keyboard\\InitialKeyboardIndicators")
        .requires_restart()
        .build(),

        ItemBuilder::new(
            "devices.bluetooth_uri",
            "蓝牙设备配对与管理",
            "Bluetooth Devices",
            "应用内开关蓝牙电源并管理已配对设备；全新蓝牙/BLE 设备的安全配对受 Windows 系统安全弹窗限制",
            BluetoothAndDevices, "蓝牙", "Bluetooth",
        )
        .pinyin("lanya shebei peidui", "lysb")
        .aliases(&["蓝牙", "连耳机", "bluetooth"])
        .uri("ms-settings:bluetooth")
        .status(Managed).risk(Medium).perm(Admin)
        .control(SettingControl::Action { action_label: "刷新蓝牙状态".into() }, SettingValue::String("idle".into()))
        .hint(r"SetupDiGetClassDevs(GUID_DEVCLASS_BLUETOOTH)+CM_Enable/Disable_DevNode; BluetoothFindFirstDevice")
        .note("系统限制说明：已配对设备的查看、电源开关与断开可在应用内完成；但新设备的安全配对向导（BLE/SSP）由 Windows 系统强制弹窗接管，第三方软件无法绕过。")
        .source_hint("Bluetooth PnP + device enumeration")
        .build(),

        ItemBuilder::new(
            "devices.printers_uri",
            "打印机和扫描仪",
            "Printers & Scanners",
            "打开 Windows 原生打印机队列与扫描仪管理页面",
            BluetoothAndDevices, "打印机和扫描仪", "Printers & scanners",
        )
        .pinyin("dayinji saomiaoyi", "dyj")
        .aliases(&["打印机", "printers"])
        .uri("ms-settings:printers")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Action { action_label: "刷新打印机列表".into() }, SettingValue::String("idle".into()))
        .hint(r"winspool EnumPrintersW / SetDefaultPrinterW")
        .note("应用内枚举已安装打印机；图形化添加向导仍可跳转系统页")
        .source_hint("Winspool 枚举")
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

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_4(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "network.dns_profile",
            "首选 DNS 解析策略",
            "Preferred DNS Profile",
            "选择常见公共 DNS、自定义首选/备用（IPv4/IPv6），或恢复 DHCP 自动获取（修改网卡 DNS 需管理员权限）",
            NetworkAndInternet, "高级网络设置", "Advanced network settings",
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
                    opt("custom", "自定义 DNS…", "Custom DNS"),
                ],
            },
            SettingValue::String("dhcp".to_string()),
        )
        .hint("Netsh / IP Helper API (SetInterfaceDnsSettings) + Backup previous DNS; custom:v4[,v4];v6:v6[,v6]")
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
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Action { action_label: "刷新 WLAN 扫描".into() }, SettingValue::String("idle".into()))
        .hint(r"WlanOpenHandle / WlanGetAvailableNetworkList / WlanGetProfileList / WlanSetProfile / WlanConnect / WlanDisconnect")
        .note("界面提供扫描列表、已保存配置连接、断开，以及 SSID+密码加入新网络（WlanSetProfile）；企业 EAP 等仍可用系统页")
        .source_hint("WLAN API SSID list")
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
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Action { action_label: "刷新 VPN 列表".into() }, SettingValue::String("idle".into()))
        .hint(r"RasEnumEntriesW / RasEnumConnectionsW / RasDialW / RasHangUpW")
        .note("界面列出 VPN 条目并支持连接/断开（经确认与操作历史）；新建向导与交互式凭据仍可用系统页")
        .source_hint("RAS phonebook")
        .build(),

        // ======================== 5. APPS ========================
        ItemBuilder::new(
            "apps.startup_impact_view",
            "开机启动项",
            "Startup apps",
            "应用内直接查看并启用/禁用 HKCU/HKLM Run 与启动文件夹开机启动项（写入 Windows StartupApproved 记录）",
            Apps, "启动", "Startup",
        )
        .pinyin("kaiji qidongxiang guanli", "kjqdx")
        .aliases(&["启动项", "开机加速", "自启动", "startup apps"])
        .tags(&["startup", "performance"])
        .uri("ms-settings:startupapps")
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Action { action_label: "刷新启动项".to_string() }, SettingValue::String("refresh".to_string()))
        .hint(r"HKCU & HKLM \Software\Microsoft\Windows\CurrentVersion\Run + Explorer\StartupApproved")
        .note("Managed：应用内直接列举并启用/禁用开机启动项（HKCU/HKLM Run 与启动文件夹），与任务管理器及 Windows 11 设置共用 StartupApproved 状态。")
        .build(),

        ItemBuilder::new(
            "apps.default_apps_uri",
            "默认应用与文件关联",
            "Default Apps",
            "应用内查看常见协议/扩展的当前默认应用；受 Windows 11 内核驱动 UCPD.sys 与 UserChoice 加密校验硬锁，第三方软件无法直接修改默认关联",
            Apps, "默认应用", "Default Apps",
        )
        .pinyin("moren yingyong wenjian guanlian", "mryy")
        .aliases(&["默认浏览器", "默认软件", "default apps"])
        .uri("ms-settings:defaultapps")
        .status(Managed).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::Action { action_label: "刷新默认关联".into() }, SettingValue::String("idle".into()))
        .hint(r"AssocQueryStringW(ASSOCSTR_FRIENDLYAPPNAME); OS-locked by UCPD.sys + UserChoice hash")
        .note("系统硬锁说明：Windows 11 通过 UCPD.sys 内核驱动与加密 UserChoice 哈希锁死默认应用修改，无公开 API 允许第三方绕过；此处应用内只读展示关联，更改时打开系统页。")
        .source_hint("AssocQueryString 只读（系统硬锁）")
        .build(),

        ItemBuilder::new(
            "apps.installed_apps_uri",
            "已安装的应用",
            "Installed apps",
            "应用内搜索、查看已安装应用（版本与发布者）并直接发起卸载",
            Apps, "已安装的应用", "Installed apps",
        )
        .pinyin("yianzhuang yingyong", "yazyy")
        .aliases(&["已安装应用", "卸载程序", "programs and features"])
        .tags(&["apps"])
        .uri("ms-settings:appsfeatures")
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Action { action_label: "刷新应用列表".into() }, SettingValue::String("refresh".into()))
        .hint(r"HKLM/HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall")
        .note("Managed：应用内直接枚举 Uninstall 注册表，支持搜索与拉起对应软件的卸载程序。")
        .build(),

        // ======================== 6. ACCOUNTS ========================
        ItemBuilder::new(
            "accounts.signin_options_uri",
            "Windows Hello 与登录选项",
            "Sign-in Options",
            "只读展示 PIN/Windows Hello 相关痕迹；注册与变更仍需系统安全 UI",
            Accounts, "登录选项", "Sign-in options",
        )
        .pinyin("denglu xuanxiang mima pin", "dlxx")
        .aliases(&["密码", "PIN码", "Windows Hello", "指纹", "人脸"])
        .uri("ms-settings:signinoptions")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("signin_options".into()))
        .hint("Ngc folder + WinBio service keys; enroll via ms-settings:signinoptions")
        .note("ReadOnly：应用内只读摘要；注册/更改保留系统页")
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
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("local_user".into()))
        .hint(r"GetUserNameEx / WHOAMI; Microsoft 账户登录向导必须走系统页")
        .note("ReadOnly：显示本机用户名、域、MSA 存储线索与 SID；不打开微软账户向导")
        .source_hint("本地账户信息")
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
            "自动设置时间",
            "Set time automatically",
            "应用内开关是否自动同步网络时间",
            TimeAndLanguage, "日期和时间", "Date & time",
        )
        .pinyin("zidong shezhi shijian", "zdssj")
        .aliases(&["自动时间", "时间同步", "NTP", "日期时间"])
        .tags(&["time"])
        .uri("ms-settings:dateandtime")
        .status(Native).risk(Low).perm(Admin)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Services\W32Time\Parameters\Type (NTP/NoSync)")
        .note("时区与夏令时见 time.time_zone / time.auto_dst；额外时钟见 time.additional_clocks")
        .build(),

        ItemBuilder::new(
            "time.time_zone",
            "时区",
            "Time zone",
            "从已安装的 Windows 时区键名列表中选择（与 tzutil / TimeZoneKeyName 一致）",
            TimeAndLanguage, "日期和时间", "Date & time",
        )
        .pinyin("shiqu timezone", "sq")
        .aliases(&["时区", "TimeZoneKeyName", "tzutil", "time zone"])
        .tags(&["time"])
        .uri("ms-settings:dateandtime")
        .status(Native).risk(Medium).perm(Admin).recoverable(true)
        .control(SettingControl::Select { options: time_zones::time_zone_select_options() }, SettingValue::String("China Standard Time".into()))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\TimeZoneInformation\TimeZoneKeyName + tzutil /s")
        .note("Native：下拉为 CLDR/Windows 时区键名；写入走 tzutil /s 并回读 TimeZoneKeyName。Windows 上会校验 HKLM\\...\\Time Zones\\{id} 存在。需管理员。不在开发机构造真实改时区。")
        .source_hint("TimeZoneKeyName / tzutil")
        .build(),

        ItemBuilder::new(
            "time.auto_dst",
            "自动调整夏令时",
            "Automatically adjust clock for daylight saving time",
            "根据时区规则自动调整夏令时（无夏令时的时区可能无明显季节变化）",
            TimeAndLanguage, "日期和时间", "Date & time",
        )
        .pinyin("xia ling shi zidong", "xlss")
        .aliases(&["夏令时", "DST", "DynamicDaylightTimeDisabled", "daylight saving"])
        .tags(&["time"])
        .uri("ms-settings:dateandtime")
        .status(Native).risk(Medium).perm(Admin).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"tzutil /s {zone} 或 {zone}_dstoff；回读 DynamicDaylightTimeDisabled（0=自动开）")
        .note("Native：仅通过 tzutil 切换当前时区的 DST；成功以 tzutil 后 DynamicDaylightTimeDisabled 回读为准。无夏令时的时区若标志不变则失败（不写 HKLM 伪造成功）。需管理员。")
        .source_hint("tzutil + DynamicDaylightTimeDisabled readback")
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
        .status(Native).risk(Medium).perm(User).requires_restart()
        .control(SettingControl::Text { placeholder: "zh-CN".into() }, SettingValue::String("zh-CN".into()))
        .hint(r"HKCU\Control Panel\Desktop\PreferredUILanguages / InstallLanguage; 语言包安装仍经系统")
        .note("应用内读写显示语言偏好；下载语言包与输入法添加向导可回落系统页")
        .source_hint("UI 语言偏好")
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
            System, "显示", "Display",
        )
        .pinyin("tuxing xingneng xianka gpu", "txxn")
        .aliases(&["独显", "显卡设置", "GPU", "DLSS", "graphics"])
        .uri("ms-settings:display-advancedgraphics")
        .status(Native).risk(Medium).perm(Admin)
        .control(SettingControl::Select {
            options: vec![
                opt("default", "系统默认 GPU 调度", "System default"),
                opt("hw_scheduling_on", "硬件加速 GPU 调度 开", "HW GPU scheduling on"),
                opt("hw_scheduling_off", "硬件加速 GPU 调度 关", "HW GPU scheduling off"),
            ],
        }, SettingValue::String("default".into()))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers\HwSchMode; 每应用 GPU 偏好见 UserGpuPreferences")
        .note("应用内切换硬件加速 GPU 调度；逐应用 GPU 指定可继续用系统高级图形页")
        .source_hint("GraphicsDrivers HwSchMode")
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
            "文本大小",
            "Text size",
            "应用内调整文本缩放百分比",
            Accessibility, "文本大小", "Text size",
        )
        .pinyin("wenben daxiao", "wbdx")
        .aliases(&["文本大小", "字体大小", "放大文字"])
        .tags(&["accessibility"])
        .uri("ms-settings:easeofaccess-display")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Select {
            options: vec![
                opt("100", "100%", "100%"),
                opt("125", "125%", "125%"),
                opt("150", "150%", "150%"),
                opt("175", "175%", "175%"),
                opt("200", "200%", "200%"),
            ],
        }, SettingValue::String("100".into()))
        .hint(r"HKCU\Software\Microsoft\Accessibility\TextScaleFactor")
        .build(),

        // ======================== 10. PRIVACY & SECURITY ========================
        ItemBuilder::new(
            "privacy.advertising_id",
            "个性化广告 ID",
            "Advertising ID",
            "允许或禁止应用使用 Windows 广告 ID 进行跨应用个性化推荐",
            PrivacyAndSecurity, "常规", "General",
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
            "控制是否在本地收集应用和浏览活动历史记录（写入 Windows 组策略 Policies 键，可能导致系统设置显示「某些设置由你的组织管理」；恢复时若原值不存在将直接删除策略值）",
            PrivacyAndSecurity, "活动历史记录", "Activity history",
        )
        .pinyin("huodong lishi jilu yinsi", "hdls")
        .aliases(&["活动历史", "隐私", "activity history"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-activityhistory")
        .status(Native).risk(Medium).perm(Admin).policy_may_lock()
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System\EnableActivityFeed")
        .note("写入组策略 Policies 键，可能使系统设置显示「某些设置由你的组织管理」。从历史恢复或回滚时，若修改前该策略值不存在，Rudderset 会删除策略值以清除组织管理提示。")
        .build(),

        ItemBuilder::new(
            "privacy.diagnostic_level",
            "诊断数据遥测级别（仅必需 / 可选）",
            "Diagnostic Telemetry Level",
            "限制 Windows 诊断数据上报级别（写入组策略 Policies\\DataCollection\\AllowTelemetry，需管理员权限，可能导致系统设置显示「某些设置由你的组织管理」；恢复时若原值不存在将删除策略值）",
            PrivacyAndSecurity, "诊断和反馈", "Diagnostics & feedback",
        )
        .pinyin("zhenduan shuju yaoce jibie", "zdsj")
        .aliases(&["遥测", "诊断数据", "telemetry"])
        .tags(&["privacy", "advanced"])
        .uri("ms-settings:privacy-feedback")
        .status(Native).risk(High).perm(Admin).advanced().policy_may_lock()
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
        .note("写入组策略 Policies 键，可能使系统设置显示「某些设置由你的组织管理」。从历史恢复或回滚时，若修改前该策略值不存在，Rudderset 会删除 AllowTelemetry 策略值。")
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

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_5(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "update.windows_update_uri",
            "Windows 更新",
            "Windows Update",
            "在应用内检查是否有更新、列出待装补丁，并下载安装（Windows Update Agent）",
            WindowsUpdate, "Windows 更新", "Windows Update",
        )
        .pinyin("windows gengxin jiancha anzhuang", "wsgx")
        .aliases(&["系统更新", "检查更新", "关更新", "windows update", "安全补丁"])
        .uri("ms-settings:windowsupdate")
        .status(Managed).risk(Medium).perm(Admin).recoverable(false)
        .control(SettingControl::Action { action_label: "检查更新".into() }, SettingValue::String("windows_update: state=idle; count=0; last_check=never; items=(none); note=not_checked_yet".into()))
        .hint(r"Microsoft.Update.Session Search/Download/Install — IsInstalled=0 and IsHidden=0")
        .note("Managed：应用内 WUA 检查/列表/安装；open 才打开系统更新页（后备）。安装需确认。")
        .source_hint("Windows Update Agent (WUA COM)")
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
        .status(Managed).risk(Critical).perm(Admin).advanced().policy_may_lock()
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
        .note("Managed：调用 DnsFlushResolverCache。失败会返回错误。刷新后的缓存内容无法从操作历史恢复。")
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
        .hint("taskkill explorer.exe of current user, then start explorer.exe and verify")
        .note("Managed：只重启当前用户的 explorer.exe，并确认它重新运行。重启不能从操作历史撤销。")
        .build(),

        // ======================== 13. INTEGRATION CENTER (ONE-CLICK WIN11 REPLACEMENT) ========================
        ItemBuilder::new(
            "integration.win_i_hotkey",
            "接管 Win+I 快捷键打开 Rudderset",
            "Intercept Win+I Hotkey",
            "开启后，Rudderset 在运行期间拦截 Win+I 并打开本应用（仅进程存活时有效，不是永久替换系统设置）。关闭即恢复；偏好会保存。不修改 SystemSettings.exe。",
            IntegrationCenter, "快捷键接管", "Hotkey Integration",
        )
        .pinyin("yijian jieguan wini kuaijiejian tidai win11 shezhi", "yjtd")
        .aliases(&["一键替代", "Win+I", "替代系统设置", "快捷键接管", "replace settings", "hotkey"])
        .tags(&["integration", "quick"])
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Rudderset\WinIHotkeyEnabled（进程内键盘钩子，仅 Rudderset 运行期间）")
        .note("仅在 Rudderset 桌面程序运行期间生效；Rudderset 退出后 Win+I 恢复打开 Windows 设置。只有钩子确实安装成功时才显示已接管，安装失败会报错。")
        .build(),

        ItemBuilder::new(
            "integration.protocol_handler",
            "注册 rudderset:// 自定义协议",
            "Register rudderset:// Protocol",
            "在当前用户注册表注册 rudderset:// 协议，便于从命令行、脚本、开始菜单或快捷方式直接呼出指定设置页",
            IntegrationCenter, "协议集成", "Protocol Handler",
        )
        .pinyin("zhuce xieyi rudderset protocol", "zcxy")
        .aliases(&["协议注册", "URL协议", "rudderset://", "protocol"])
        .tags(&["integration"])
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Classes\rudderset\shell\open\command")
        .build(),

        ItemBuilder::new(
            "integration.auto_start_tray",
            "开机静默驻留托盘（极速呼出）",
            "Auto-Start in System Tray",
            "登录后常驻托盘，Win+I 可直接打开 Rudderset",
            IntegrationCenter, "驻留与启动", "Tray & Startup",
        )
        .pinyin("kaiji jingmo zhuliu tuopan jisu huchu", "kjtuopan")
        .aliases(&["开机自启", "托盘驻留", "秒开", "auto start", "tray"])
        .tags(&["integration"])
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Rudderset")
        .build(),

        ItemBuilder::new(
            "integration.start_menu_pin",
            "在开始菜单创建「Rudderset」快捷方式",
            "Create Start Menu Shortcut",
            "在当前用户开始菜单创建 Rudderset.lnk 快捷方式；关闭时删除该快捷方式（不会自动固定到任务栏）",
            IntegrationCenter, "快捷方式", "Shortcuts",
        )
        .pinyin("kaishi caidan zhuomian kuaijiefangshi renwulan", "kscdkj")
        .aliases(&["固定任务栏", "开始菜单图标", "桌面快捷方式", "pin taskbar"])
        .tags(&["integration"])
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"%APPDATA%\Microsoft\Windows\Start Menu\Programs\Rudderset.lnk")
        .build(),

        // ======================== EXPANDED WIN11 STRUCTURE + SUGGESTION ITEMS ========================

        // --- System: Display / Sound / Power / Storage / About extras ---
        ItemBuilder::new(
            "system.display_night_light",
            "夜间模式（护眼）",
            "Night light",
            "降低蓝光，适合夜间使用；读写系统 CloudStore 夜间模式状态并回读验证",
            System, "显示", "Display",
        )
        .pinyin("yejian moshi huyan", "yjms")
        .aliases(&["夜间模式", "护眼", "蓝光", "night light", "太亮了"])
        .tags(&["display", "quick"])
        .uri("ms-settings:nightlight")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU CloudStore bluelightreductionstate Data blob（Bond CompactBinary）")
        .note("NATIVE：仅切换开关状态（CloudStore state）；日程/色温仍可用系统页。写入后注册表回读验证。")
        .source_hint("系统夜间模式状态")
        .build(),


        ItemBuilder::new(
            "system.rotation_lock",
            "旋转锁定",
            "Rotation lock",
            "锁定屏幕方向，防止平板/二合一设备自动旋转（依赖设备传感器）",
            System, "显示", "Display",
        )
        .pinyin("xuanzhuan suoding", "xzsd")
        .aliases(&["屏幕旋转", "方向锁定", "AutoRotation", "rotation lock"])
        .tags(&["display"])
        .uri("ms-settings:display")
        .status(Native).risk(Low).perm(Admin).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\AutoRotation\Enable (0=锁定开, 1=锁定关/允许旋转)")
        .note("Native：写入 AutoRotation\\Enable 并回读。无自动旋转硬件时设置页可能灰显，本项仍可读写注册表。")
        .source_hint("AutoRotation\\Enable")
        .build(),

        ItemBuilder::new(
            "system.display_scale",
            "缩放与布局",
            "Display scale",
            "应用内设置主显示器缩放（100%–200%）。更改后通常需要注销才能完全生效",
            System, "显示", "Display",
        )
        .pinyin("suofang yu buju", "sfybj")
        .aliases(&["缩放", "DPI", "显示缩放", "125%", "150%"])
        .tags(&["system", "display"])
        .uri("ms-settings:display")
        .status(Native).risk(Medium).perm(User).requires_restart()
        .control(SettingControl::Select {
            options: vec![
                opt("100", "100%", "100%"),
                opt("125", "125%", "125%"),
                opt("150", "150%", "150%"),
                opt("175", "175%", "175%"),
                opt("200", "200%", "200%"),
            ],
        }, SettingValue::String("100".into()))
        .hint(r"HKCU\Control Panel\Desktop\LogPixels (96=100%) + Win8DpiScaling")
        .note("分辨率/刷新率与 HDR 探测见 system.display_uri（Native）；已连接显示器/主显示器见 system.display_topology（Managed 列表+设主屏，非完整布局编辑）")
        .build(),

        ItemBuilder::new(
            "system.sound_output_volume",
            "主音量（系统输出）",
            "Master output volume",
            "调节当前默认播放设备的主音量",
            System, "声音", "Sound",
        )
        .pinyin("zhuyinliang shuchu", "zyl")
        .aliases(&["音量", "声音大小", "volume", "静音"])
        .tags(&["sound", "quick"])
        .uri("ms-settings:sound")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Range { min: 0, max: 100, step: 1, unit: "%".into() }, SettingValue::Int(50))
        .hint("waveOutGetVolume / waveOutSetVolume (same as system.sound_uri)")
        .note("Managed: shares WinMM master volume with system.sound_uri")
        .source_hint("用户设置")
        .build(),

        ItemBuilder::new(
            "system.sound_advanced",
            "通信时降低其他音量",
            "Communication audio ducking",
            "应用内设置通讯时对其它声音的衰减（mmsys.cpl 通信选项卡核心项）",
            System, "声音", "Sound",
        )
        .pinyin("tongxin yinliang jiangdi", "txyli")
        .aliases(&["降低音量", "ducking", "通讯音量", "通信闪避"])
        .tags(&["system", "sound", "advanced"])
        .uri("ms-settings:sound")
        .status(Managed).risk(Low).perm(User).advanced()
        .control(SettingControl::Select {
            options: vec![
                opt("mute", "静音", "Mute"),
                opt("reduce_80", "降低 80%", "Reduce 80%"),
                opt("reduce_50", "降低 50%", "Reduce 50%"),
                opt("do_nothing", "不操作", "Do nothing"),
            ],
        }, SettingValue::String("reduce_80".into()))
        .hint(r"UserDuckingPreference (HKCU Multimedia\\Audio)")
        .note("通信闪避可写并回读；默认/通信端点、独占、增强禁用、空间音效在 system.sound_endpoints")
        .build(),

        ItemBuilder::new(
            "system.sound_endpoints",
            "音频设备与高级属性",
            "Audio devices and advanced properties",
            "枚举播放/录制设备；应用内设置默认与通信端点、独占模式、禁用增强、空间音效（经确认、回读与操作历史）",
            System, "声音", "Sound",
        )
        .pinyin("yinpin shebei shuchu shuru", "ypsb")
        .aliases(&["播放设备", "录音设备", "默认声音设备", "audio devices", "独占模式", "空间音频", "音频增强", "通信设备"])
        .tags(&["sound", "devices"])
        .uri("ms-settings:sound")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Action { action_label: "刷新音频设备列表".into() }, SettingValue::String("idle".into()))
        .hint(r"IMMDeviceEnumerator + IPolicyConfig SetDefaultEndpoint/Get-SetPropertyValue; WinMM fallback list")
        .note("应用内：默认输出/输入、通信默认、独占允许/优先级、禁用增强、空间音效(off/windows_sonic)；均要求回读。厂商空间格式 GUID 只读展示")
        .source_hint("Core Audio / IPolicyConfig")
        .build(),

        ItemBuilder::new(
            "system.sound_volume_mixer",
            "音量混合器（按应用）",
            "Volume mixer (per app)",
            "应用内列出默认播放设备上的音频会话，调节各应用音量与静音并回读确认",
            System, "声音", "Sound",
        )
        .pinyin("yinliang hunheqi an yingyong", "ylhhq")
        .aliases(&["音量混合器", "应用音量", "volume mixer", "per-app volume", "混音器"])
        .tags(&["sound", "mixer", "quick"])
        .uri("ms-settings:apps-volume")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Action { action_label: "刷新会话列表".into() }, SettingValue::String("idle".into()))
        .hint(r"IAudioSessionManager2 / IAudioSessionControl2 / ISimpleAudioVolume")
        .note("Managed：枚举默认输出上的会话；volume:<pid>:<0-100> 与 mute:<pid>:<0|1> 写入后回读。系统音效会话 pid=0。不是打开系统页假装完成。")
        .source_hint("Core Audio session API")
        .build(),

                ItemBuilder::new(
            "system.display_topology",
            "已连接显示器、主屏与排列",
            "Connected displays, primary & arrangement",
            "应用内列出已连接显示器（位置/方向/主屏），可设主屏、相对放置与旋转；不是拖拽画布编辑器",
            System, "显示", "Display",
        )
        .pinyin("yilianjie xianshiqi zhu xianshiqi pailie", "yljxsq")
        .aliases(&["主显示器", "多显示器", "primary display", "connected displays", "显示拓扑", "显示器排列", "屏幕方向"])
        .tags(&["display", "multi-monitor"])
        .uri("ms-settings:display")
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Action { action_label: "刷新显示器列表".into() }, SettingValue::String("idle".into()))
        .hint(r"EnumDisplayDevicesW + EnumDisplaySettingsW(pos/ori) + ChangeDisplaySettingsExW(CDS_UPDATEREGISTRY|CDS_NORESET|CDS_SET_PRIMARY) + commit readback")
        .note("Managed：列表含 pos/ori；primary:/place:/orient:/move:/layout: 写入后回读。主屏固定 (0,0)。不是拖拽画布编辑器。分辨率见 system.display_uri。")
        .source_hint("Display API")
        .build(),



        ItemBuilder::new(
            "system.power_screen_timeout",
            "关闭屏幕时间（接通电源）",
            "Screen timeout (plugged in)",
            "设置接通电源时关闭显示器前的分钟数",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("guanbi pingmu shijian", "gbpm")
        .aliases(&["息屏", "关闭屏幕", "screen timeout", "显示器超时"])
        .tags(&["power", "quick"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Select {
            options: vec![
                opt("1", "1 分钟", "1 minute"),
                opt("5", "5 分钟", "5 minutes"),
                opt("10", "10 分钟", "10 minutes"),
                opt("15", "15 分钟", "15 minutes"),
                opt("30", "30 分钟", "30 minutes"),
                opt("0", "从不", "Never"),
            ],
        }, SettingValue::String("10".into()))
        .hint(r"powercfg /change monitor-timeout-ac")
        .source_hint("用户电源方案；策略可覆盖")
        .policy_may_lock()
        .build(),

        ItemBuilder::new(
            "system.power_sleep_timeout",
            "睡眠时间（接通电源）",
            "Sleep timeout (plugged in)",
            "设置接通电源时进入睡眠前的分钟数",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("shuimian shijian", "smsj")
        .aliases(&["睡眠", "休眠", "sleep", "合盖"])
        .tags(&["power", "quick"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Select {
            options: vec![
                opt("5", "5 分钟", "5 minutes"),
                opt("10", "10 分钟", "10 minutes"),
                opt("15", "15 分钟", "15 minutes"),
                opt("30", "30 分钟", "30 minutes"),
                opt("60", "1 小时", "1 hour"),
                opt("0", "从不", "Never"),
            ],
        }, SettingValue::String("30".into()))
        .hint(r"powercfg /change standby-timeout-ac")
        .policy_may_lock()
        .build(),

        ItemBuilder::new(
            "system.power_screen_timeout_battery",
            "关闭屏幕时间（使用电池）",
            "Screen timeout (on battery)",
            "设置使用电池时关闭显示器前的分钟数",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("guanbi pingmu shijian dianchi", "gbpmdc")
        .aliases(&["电池息屏", "关闭屏幕电池", "screen timeout battery", "monitor-timeout-dc"])
        .tags(&["power", "battery", "quick"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("1", "1 分钟", "1 minute"),
                opt("5", "5 分钟", "5 minutes"),
                opt("10", "10 分钟", "10 minutes"),
                opt("15", "15 分钟", "15 minutes"),
                opt("30", "30 分钟", "30 minutes"),
                opt("0", "从不", "Never"),
            ],
        }, SettingValue::String("5".into()))
        .hint(r"powercfg /change monitor-timeout-dc")
        .note("Native：powercfg 读写当前方案直流 VIDEOIDLE 分钟数并回读。与接通电源项分开。")
        .source_hint("powercfg monitor-timeout-dc")
        .policy_may_lock()
        .build(),

        ItemBuilder::new(
            "system.power_sleep_timeout_battery",
            "睡眠时间（使用电池）",
            "Sleep timeout (on battery)",
            "设置使用电池时进入睡眠前的分钟数",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("shuimian shijian dianchi", "smsjdc")
        .aliases(&["电池睡眠", "sleep battery", "standby-timeout-dc"])
        .tags(&["power", "battery", "quick"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("5", "5 分钟", "5 minutes"),
                opt("10", "10 分钟", "10 minutes"),
                opt("15", "15 分钟", "15 minutes"),
                opt("30", "30 分钟", "30 minutes"),
                opt("60", "1 小时", "1 hour"),
                opt("0", "从不", "Never"),
            ],
        }, SettingValue::String("15".into()))
        .hint(r"powercfg /change standby-timeout-dc")
        .note("Native：powercfg 读写当前方案直流 STANDBYIDLE 分钟数并回读。与接通电源项分开。")
        .source_hint("powercfg standby-timeout-dc")
        .policy_may_lock()
        .build(),


        ItemBuilder::new(
            "system.power_lid_action",
            "合盖动作",
            "Lid close action",
            "笔记本合上盖子时：睡眠 / 休眠 / 关机 / 什么也不做",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("hegai budongzuo hegai bushuimian", "hgdz")
        .aliases(&["合盖不休眠", "合盖", "lid close", "合上盖子"])
        .tags(&["power", "laptop"])
        .uri("ms-settings:powersleep")
        .status(Managed).risk(Medium).perm(Admin)
        .control(SettingControl::Select {
            options: vec![
                opt("sleep", "睡眠", "Sleep"),
                opt("hibernate", "休眠", "Hibernate"),
                opt("shutdown", "关机", "Shut down"),
                opt("do_nothing", "什么也不做", "Do nothing"),
            ],
        }, SettingValue::String("sleep".into()))
        .hint(r"powercfg /setacvalueindex SCHEME_CURRENT SUB_BUTTONS LIDACTION")
        .source_hint("电源计划；可能需管理员")
        .requires_restart()
        .note("对应建议：口语「合盖不休眠」应能搜到并直达")
        .build(),

        
        ItemBuilder::new(
            "system.power_hibernate_timeout",
            "休眠时间（接通电源）",
            "Hibernate timeout (plugged in)",
            "设置接通电源时进入休眠前的分钟数（0=从不）",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("xiumian shijian jietong", "xmsj")
        .aliases(&["休眠超时", "hibernate-timeout-ac", "hibernate after"])
        .tags(&["power"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("60", "1 小时", "1 hour"),
                opt("120", "2 小时", "2 hours"),
                opt("180", "3 小时", "3 hours"),
                opt("0", "从不", "Never"),
            ],
        }, SettingValue::String("0".into()))
        .hint(r"powercfg /change hibernate-timeout-ac")
        .note("Native：powercfg 读写当前方案交流 HIBERNATEIDLE 分钟数并回读。休眠可用与否取决于系统是否启用休眠。")
        .source_hint("powercfg hibernate-timeout-ac")
        .policy_may_lock()
        .build(),

        ItemBuilder::new(
            "system.power_hibernate_timeout_battery",
            "休眠时间（使用电池）",
            "Hibernate timeout (on battery)",
            "设置使用电池时进入休眠前的分钟数（0=从不）",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("xiumian shijian dianchi", "xmdc")
        .aliases(&["电池休眠", "hibernate-timeout-dc"])
        .tags(&["power", "battery"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("30", "30 分钟", "30 minutes"),
                opt("60", "1 小时", "1 hour"),
                opt("120", "2 小时", "2 hours"),
                opt("0", "从不", "Never"),
            ],
        }, SettingValue::String("0".into()))
        .hint(r"powercfg /change hibernate-timeout-dc")
        .note("Native：powercfg 读写当前方案直流 HIBERNATEIDLE 分钟数并回读。")
        .source_hint("powercfg hibernate-timeout-dc")
        .policy_may_lock()
        .build(),

        ItemBuilder::new(
            "system.power_disk_timeout",
            "关闭硬盘时间（接通电源）",
            "Turn off hard disk after (plugged in)",
            "设置接通电源时关闭硬盘前的分钟数（0=从不）",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("guanbi yingpan shijian", "gbyp")
        .aliases(&["硬盘关闭", "disk-timeout-ac", "turn off hard disk"])
        .tags(&["power"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("20", "20 分钟", "20 minutes"),
                opt("30", "30 分钟", "30 minutes"),
                opt("60", "1 小时", "1 hour"),
                opt("0", "从不", "Never"),
            ],
        }, SettingValue::String("0".into()))
        .hint(r"powercfg /change disk-timeout-ac")
        .note("Native：powercfg 读写当前方案交流 DISKIDLE 分钟数并回读。笔记本 SSD 上可能影响有限。")
        .source_hint("powercfg disk-timeout-ac")
        .policy_may_lock()
        .build(),

        ItemBuilder::new(
            "system.power_disk_timeout_battery",
            "关闭硬盘时间（使用电池）",
            "Turn off hard disk after (on battery)",
            "设置使用电池时关闭硬盘前的分钟数（0=从不）",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("guanbi yingpan dianchi", "gbypdc")
        .aliases(&["电池硬盘关闭", "disk-timeout-dc"])
        .tags(&["power", "battery"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("10", "10 分钟", "10 minutes"),
                opt("20", "20 分钟", "20 minutes"),
                opt("30", "30 分钟", "30 minutes"),
                opt("0", "从不", "Never"),
            ],
        }, SettingValue::String("0".into()))
        .hint(r"powercfg /change disk-timeout-dc")
        .note("Native：powercfg 读写当前方案直流 DISKIDLE 分钟数并回读。")
        .source_hint("powercfg disk-timeout-dc")
        .policy_may_lock()
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_6(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
ItemBuilder::new(
            "system.power_fast_startup",
            "快速启动",
            "Fast startup",
            "关机时使用混合关机以加快下次开机（可能影响双系统）",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("kuaisu qidong", "ksqd")
        .aliases(&["快速启动", "混合关机", "fast startup"])
        .uri("ms-settings:powersleep")
        .status(Managed).risk(Medium).perm(Admin).advanced()
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power\HiberbootEnabled")
        .requires_restart()
        .policy_may_lock()
        .build(),

        ItemBuilder::new(
            "system.power_plan_custom",
            "自定义电源计划与高级电源选项",
            "Custom power plans",
            "创建/编辑电源计划、USB 选择性暂停等高级项。完整电源方案编辑标记为 MANAGED",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("zidingyi dianyuan jihua", "zddy")
        .aliases(&["电源计划", "USB 选择性暂停", "高性能", "平衡", "power plan"])
        .status(Managed).risk(Medium).perm(Admin).advanced()
        .control(SettingControl::Select {
            options: vec![
                opt("balanced", "平衡", "Balanced"),
                opt("high_performance", "高性能", "High performance"),
                opt("power_saver", "节能", "Power saver"),
            ],
        }, SettingValue::String("balanced".into()))
        .hint("powercfg /list + /setactive")
        .source_hint("当前活动电源方案")
        .build(),

        
        ItemBuilder::new(
            "system.recycle_confirm_delete",
            "删除时显示确认对话框",
            "Display delete confirmation dialog",
            "将文件移到回收站前弹出确认提示（回收站属性）",
            System, "存储", "Storage",
        )
        .pinyin("shanchu queren duihuakuang", "scqr")
        .aliases(&["删除确认", "ConfirmFileDelete", "recycle bin confirm", "删除提示"])
        .tags(&["storage", "explorer", "safety"])
        .uri("ms-settings:storagesense")
        .status(Native).risk(Low).perm(User).recoverable(true).policy_may_lock()
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Policies\Explorer\ConfirmFileDelete")
        .note("Native：写入当前用户组策略键 Policies\\Explorer\\ConfirmFileDelete（可能导致相关设置显示「由你的组织管理」）。恢复时若原值不存在将删除该策略值。")
        .source_hint("Policies\\Explorer\\ConfirmFileDelete")
        .build(),

ItemBuilder::new(
            "system.disk_management",
            "磁盘管理（预览 / 门禁）",
            "Disk management (preview gated)",
            "列出卷并生成分区/格式化预览计划。开发与默认模式下绝不对真实磁盘执行格式化或分区写入",
            System, "存储", "Storage",
        )
        .pinyin("cipan guanli fenqu", "cpgl")
        .aliases(&["磁盘管理", "分区", "格式化", "盘符", "diskmgmt"])
        .tags(&["system", "storage", "advanced"])
        .status(Managed).risk(Critical).perm(Admin).advanced()
        .control(SettingControl::Select {
            options: vec![
                opt("list", "仅列出卷（安全）", "List volumes"),
                opt("preview_shrink", "预览压缩卷（不写入）", "Preview shrink"),
                opt("preview_format", "预览格式化（不写入）", "Preview format"),
                opt("blocked_execute", "执行真实写入（默认拒绝）", "Execute (blocked)"),
            ],
        }, SettingValue::String("list".into()))
        .hint("sysinfo volumes + gated preview; format/partition never touches real disks in this build")
        .note("建议项：磁盘管理。真实分区/格式化保持门禁")
        .build(),

        ItemBuilder::new(
            "system.storage_spaces",
            "存储空间",
            "Storage Spaces",
            "存储池与虚拟磁盘管理",
            System, "存储", "Storage",
        )
        .pinyin("cunchu kongjian", "cckj")
        .aliases(&["存储空间", "storage spaces"])
        .status(Managed).risk(High).perm(Admin).advanced()
        .control(SettingControl::Select {
            options: vec![
                opt("list", "仅列出存储池（安全）", "List pools"),
                opt("preview", "预览虚拟磁盘（不写入）", "Preview"),
                opt("blocked_mutate", "创建/删除池（默认拒绝）", "Mutate blocked"),
            ],
        }, SettingValue::String("list".into()))
        .hint("Storage Spaces enumeration only; create/delete/format pools blocked in this build")
        .note("建议项：存储空间。仅枚举/预览；禁止格式化或摧毁存储池")
        .source_hint("Storage Spaces list-only")
        .build(),

        ItemBuilder::new(
            "system.multitasking_uri",
            "Alt+Tab 显示内容",
            "Alt+Tab filter",
            "应用内设置 Alt+Tab 是仅窗口还是包含标签页（贴靠布局见独立开关）",
            System, "多任务处理", "Multitasking",
        )
        .pinyin("duorenwu alt tab", "drw")
        .aliases(&["多任务", "虚拟桌面", "Alt+Tab", "贴靠"])
        .tags(&["system"])
        .uri("ms-settings:multitasking")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Select {
            options: vec![
                opt("windows_only", "仅窗口", "Windows only"),
                opt("windows_and_tabs", "窗口和标签页", "Windows and tabs"),
            ],
        }, SettingValue::String("windows_and_tabs".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\MultiTaskingAltTabFilter")
        .build(),

        ItemBuilder::new(
            "system.projecting_uri",
            "投影到此电脑",
            "Projecting to this PC",
            "无线投影接收设置",
            System, "投影到此电脑", "Projecting to this PC",
        )
        .pinyin("touying dao ci diannao", "ty")
        .aliases(&["投影", "Miracast"])
        .uri("ms-settings:project")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Select {
            options: vec![
                opt("disabled", "始终关闭", "Always off"),
                opt("available", "随处可用", "Available everywhere"),
                opt("secure", "仅安全网络可用", "Secure networks only"),
            ],
        }, SettingValue::String("disabled".into()))
        .hint(r"HKLM\SOFTWARE\Microsoft\MiracastReceiver\*")
        .source_hint("MiracastReceiver 策略")
        .build(),

        ItemBuilder::new(
            "system.nearby_sharing",
            "附近共享",
            "Nearby sharing",
            "允许附近设备共享文件",
            System, "附近共享", "Nearby sharing",
        )
        .pinyin("fujin gongxiang", "fjgx")
        .aliases(&["附近共享", "nearby sharing"])
        .uri("ms-settings:crossdevice")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\CDP\NearShareChannelUserAuthZ")
        .build(),

        ItemBuilder::new(
            "system.clipboard_sync",
            "跨设备剪贴板同步",
            "Clipboard sync across devices",
            "通过微软账户在设备间同步剪贴板",
            System, "剪贴板", "Clipboard",
        )
        .pinyin("jianqieban tongbu", "jqbtb")
        .aliases(&["剪贴板同步", "云剪贴板"])
        .uri("ms-settings:clipboard")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Clipboard\EnableCloudClipboard")
        .note("Native：写入 EnableCloudClipboard 并回读（跨设备同步）。剪贴板历史见 system.clipboard_history（EnableClipboardHistory）。")
        .source_hint(r"Clipboard\EnableCloudClipboard")
        .build(),

        ItemBuilder::new(
            "system.clipboard_suggested_actions",
            "剪贴板建议的操作",
            "Clipboard suggested actions",
            "复制日期、时间或电话号码等时显示建议操作（SmartClipboard；Disabled 反转）",
            System, "剪贴板", "Clipboard",
        )
        .pinyin("jianqieban jianyide caozuo", "jqbjy")
        .aliases(&["建议的操作", "Suggested actions", "SmartClipboard"])
        .tags(&["system", "clipboard"])
        .uri("ms-settings:clipboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\SmartActionPlatform\SmartClipboard\Disabled")
        .note("Native：写入 SmartClipboard\\Disabled（0=开/1=关）并回读为开关语义。部分 Win11 版本已弃用部分建议触发场景。")
        .source_hint(r"SmartClipboard\Disabled")
        .build(),

        ItemBuilder::new(
            "system.environment_variables",
            "用户环境变量",
            "User environment variables",
            "应用内读写当前用户环境变量，格式 NAME=value；空 value 表示删除该变量",
            System, "系统信息", "About",
        )
        .pinyin("huanjing bianliang", "hjbl")
        .aliases(&["环境变量", "PATH", "Environment", "sysdm.cpl"])
        .tags(&["system", "advanced"])
        .status(Native).risk(High).perm(User).advanced()
        .control(SettingControl::Text { placeholder: "PATH=C:\\Tools;%PATH%".into() }, SettingValue::String(String::new()))
        .hint(r"HKCU\Environment + WM_SETTINGCHANGE Environment")
        .note("建议项：用户环境变量已原生；机器级见 system.machine_environment_variables")
        .requires_restart()
        .build(),

        ItemBuilder::new(
            "system.machine_environment_variables",
            "系统环境变量（机器级）",
            "Machine environment variables",
            "受控读写 HKLM 机器级环境变量，格式 NAME=value；空 value 表示删除。通常需要管理员；写入后广播 Environment",
            System, "系统信息", "About",
        )
        .pinyin("xitong huanjing bianliang jiqi", "xthjbl")
        .aliases(&["系统环境变量", "机器 PATH", "系统 PATH", "machine environment", "HKLM Environment"])
        .tags(&["system", "advanced"])
        .status(Managed).risk(High).perm(Admin).advanced().recoverable(true)
        .control(SettingControl::Text { placeholder: "Path=C:\\Tools;%Path%".into() }, SettingValue::String(String::new()))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment + WM_SETTINGCHANGE")
        .note("Managed：真实写入机器级环境变量并回读；不会自动重启已启动进程。用户级见 system.environment_variables。")
        .source_hint("HKLM Session Manager\\Environment")
        .requires_restart()
        .build(),

        ItemBuilder::new(
            "system.performance_options",
            "性能选项（视觉效果）",
            "Performance visual effects",
            "应用内设置视觉效果配置文件",
            System, "系统信息", "About",
        )
        .pinyin("xingneng xuanxiang", "xnxz")
        .aliases(&["性能选项", "视觉效果", "虚拟内存", "动画效果"])
        .tags(&["system", "advanced"])
        .status(Native).risk(Medium).perm(User).advanced()
        .control(SettingControl::Select {
            options: vec![
                opt("let_windows", "让 Windows 选择", "Let Windows decide"),
                opt("best_appearance", "调整为最佳外观", "Best appearance"),
                opt("best_performance", "调整为最佳性能", "Best performance"),
            ],
        }, SettingValue::String("let_windows".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects\VisualFXSetting")
        .note("建议项：视觉效果主体；虚拟内存页面文件仍偏高级")
        .build(),

        ItemBuilder::new(
            "system.startup_recovery",
            "失败时自动重启",
            "Auto reboot on system failure",
            "应用内设置系统失败（蓝屏）后是否自动重启",
            System, "系统信息", "About",
        )
        .pinyin("qidong he guzhang huifu", "qdgz")
        .aliases(&["启动和故障恢复", "自动重启", "蓝屏重启"])
        .tags(&["system", "advanced"])
        .status(Native).risk(High).perm(Admin).advanced()
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\CrashControl\AutoReboot")
        .note("启动和故障恢复之一：失败后自动重启；调试转储类型见 system.startup_recovery_dump")
        .build(),

        ItemBuilder::new(
            "system.startup_recovery_dump",
            "写入调试信息（转储类型）",
            "Write debugging information",
            "应用内设置系统失败时写入的内存转储类型（需管理员；对应 sysdm 启动和故障恢复）",
            System, "系统信息", "About",
        )
        .pinyin("xieru tiaoshi xinxi zhuan chu", "xrts")
        .aliases(&["调试信息", "内存转储", "crash dump", "小内存转储", "完整内存转储", "自动内存转储"])
        .tags(&["system", "advanced", "crash"])
        .status(Native).risk(High).perm(Admin).advanced()
        .control(SettingControl::Select {
            options: vec![
                opt("none", "无", "None"),
                opt("small", "小内存转储 (256 KB)", "Small memory dump"),
                opt("kernel", "内核内存转储", "Kernel memory dump"),
                opt("complete", "完整内存转储", "Complete memory dump"),
                opt("automatic", "自动内存转储", "Automatic memory dump"),
            ],
        }, SettingValue::String("automatic".into()))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\CrashControl\CrashDumpEnabled")
        .note("Native：写入 CrashDumpEnabled 并回读。转储文件路径等更细项仍可能需 sysdm。")
        .source_hint("CrashControl CrashDumpEnabled")
        .build(),

        ItemBuilder::new(
            "system.user_profiles",
            "用户配置文件",
            "User profiles",
            "应用内列举 ProfileList 用户配置文件；系统对话框仅为删除/复制后备（应用内永不删除）",
            System, "系统信息", "About",
        )
        .pinyin("yonghu peizhi wenjian", "yhpz")
        .aliases(&["用户配置文件", "user profiles", "sysdm profiles", "配置文件删除"])
        .tags(&["system", "advanced", "accounts"])
        .status(Managed).risk(High).perm(Admin).advanced()
        .control(SettingControl::Text { placeholder: "refresh 或 open".into() }, SettingValue::String("refresh".into()))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList + rundll32 sysdm.cpl,EditUserProfiles")
        .note("Managed：应用内列举 ProfileList；open 为 sysdm 对话框后备。Rudderset 永不在应用内删除用户配置文件。")
        .source_hint("ProfileList (open sysdm = fallback only)")
        .build(),

        ItemBuilder::new(
            "system.system_restore",
            "创建系统还原点",
            "Create system restore point",
            "应用内通过 Checkpoint-Computer 创建还原点并校验；回滚到旧点保持门禁",
            System, "系统信息", "About",
        )
        .pinyin("xitong huanyuan", "xthy")
        .aliases(&["系统还原", "还原点", "System Restore"])
        .tags(&["system", "advanced"])
        .status(Managed).risk(High).perm(Admin).advanced()
        .control(SettingControl::Action { action_label: "创建还原点".into() }, SettingValue::String("idle".into()))
        .hint("Checkpoint-Computer / Get-ComputerRestorePoint; restore_to: gated")
        .note("Managed：真实创建还原点；失败（含 24h 频率限制）会返回错误，不写 Rudderset 面包屑")
        .build(),

        // --- Devices ---
        ItemBuilder::new(
            "devices.device_manager",
            "设备管理器操作",
            "Device Manager actions",
            "应用内枚举 PnP 设备，并按实例 ID 启用/禁用（需确认与管理员权限）",
            BluetoothAndDevices, "设备", "Devices",
        )
        .pinyin("shebei guanliqi", "sbglq")
        .aliases(&["设备管理器", "禁用设备", "驱动", "错误代码", "devmgmt"])
        .tags(&["devices", "advanced"])
        .status(Managed).risk(High).perm(Admin).advanced()
        .control(SettingControl::Text { placeholder: "refresh 或 enable:<实例ID> / disable:<实例ID>".into() }, SettingValue::String("refresh".into()))
        .hint("SetupDiGetClassDevsW + CM_Enable/Disable_DevNode; value lists on|off|name|instanceId")
        .note("Managed：真实枚举与启停；无实例 ID 的 disable_selected/enable_selected 会失败")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_uri",
            "有鼠标时保持触摸板开启",
            "Leave touchpad on when a mouse is connected",
            "连接鼠标时仍保持触摸板可用（PrecisionTouchPad LeaveOnWithMouse；不是触摸板总开关）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("you shubiao shi baochi chumo ban kaiqi", "ysb")
        .aliases(&["有鼠标时保持触摸板开启", "LeaveOnWithMouse", "keep touchpad on with mouse", "连接鼠标时保持触摸板开启"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\LeaveOnWithMouse")
        .note("Native：写入 LeaveOnWithMouse 并回读。标题已按真实键纠正；触摸板总开关/手势见同分类其他项。")
        .source_hint(r"PrecisionTouchPad\LeaveOnWithMouse")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_tap",
            "触摸板轻击以点击",
            "Touchpad tap to click",
            "允许用触摸板轻击代替按下物理按键",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban qingji dianji", "cmbqj")
        .aliases(&["轻击", "点击", "TapsEnabled", "tap to click"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\TapsEnabled")
        .note("Native：写入 PrecisionTouchPad TapsEnabled 并回读。与「有鼠标时保持触摸板开启」分开。")
        .source_hint("PrecisionTouchPad\\TapsEnabled")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_reverse_scrolling",
            "触摸板滚动方向向下移动向上滚动",
            "Touchpad reverse scrolling",
            "反转触摸板双指滚动方向（向下移动内容向上滚动）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban gundong fangxiang", "cmbgd")
        .aliases(&["自然滚动", "ReverseScrollingDirection", "scroll direction"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\ReverseScrollingDirection")
        .note("Native：写入 PrecisionTouchPad ReverseScrollingDirection 并回读。")
        .source_hint("PrecisionTouchPad\\ReverseScrollingDirection")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_two_finger_tap",
            "触摸板双指轻击以右键单击",
            "Touchpad two-finger tap",
            "用双指轻击触摸板执行右键单击（Precision Touchpad TwoFingerTapEnabled）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban shuangzhi qingji", "cmbsz")
        .aliases(&["双指轻击", "TwoFingerTapEnabled", "two-finger tap"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\TwoFingerTapEnabled")
        .note("Native：写入 TwoFingerTapEnabled 并回读（非零=开）。")
        .source_hint("PrecisionTouchPad\\TwoFingerTapEnabled")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_tap_and_drag",
            "触摸板点按并拖动",
            "Touchpad tap and drag",
            "轻击两次并按住以拖动项目（Precision Touchpad TapAndDrag）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban dianji tuodong", "cmbjtd")
        .aliases(&["点按拖动", "TapAndDrag", "tap and drag"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\TapAndDrag")
        .note("Native：写入 TapAndDrag 并回读（非零=开）。")
        .source_hint("PrecisionTouchPad\\TapAndDrag")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_two_finger_scroll",
            "触摸板拖动两指进行滚动",
            "Touchpad two-finger scrolling",
            "用两指在触摸板上拖动进行滚动（Precision Touchpad PanEnabled）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban liangzhi gundong", "cmblz")
        .aliases(&["双指滚动", "PanEnabled", "two-finger scroll"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\PanEnabled")
        .note("Native：写入 PanEnabled 并回读（非零=开）。")
        .source_hint("PrecisionTouchPad\\PanEnabled")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_pinch_zoom",
            "触摸板捏合缩放",
            "Touchpad pinch to zoom",
            "用双指捏合在触摸板上缩放（Precision Touchpad ZoomEnabled）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban niehe suofang", "cmbnh")
        .aliases(&["捏合缩放", "ZoomEnabled", "pinch zoom"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\ZoomEnabled")
        .note("Native：写入 ZoomEnabled 并回读（非零=开）。")
        .source_hint("PrecisionTouchPad\\ZoomEnabled")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_7(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "devices.touchpad_right_click_zone",
            "按触摸板右下角以右键单击",
            "Touchpad right-click zone",
            "按下触摸板右下角执行右键单击（Precision Touchpad RightClickZoneEnabled）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban youxiajiao youjian", "cmbyxj")
        .aliases(&["右下角右键", "RightClickZoneEnabled", "right-click zone"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\RightClickZoneEnabled")
        .note("Native：写入 RightClickZoneEnabled 并回读（非零=开）。")
        .source_hint("PrecisionTouchPad\\RightClickZoneEnabled")
        .build(),



        ItemBuilder::new(
            "devices.touchpad_cursor_speed",
            "触摸板光标速度",
            "Touchpad cursor speed",
            "调整精确触摸板指针移动速度（设置里 1–10 对应注册表 CursorSpeed 2–20）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban guangbiao sudu", "cmb")
        .aliases(&["触摸板速度", "CursorSpeed", "touchpad cursor speed", "触控板速度"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 1, max: 10, step: 1, unit: "".into() }, SettingValue::Int(5))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\CursorSpeed")
        .note("Native：写入 CursorSpeed=档位×2（2–20）并回读。注册表改动后部分设备需注销才完全生效。")
        .source_hint("PrecisionTouchPad\\CursorSpeed")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_sensitivity",
            "触摸板灵敏度",
            "Touchpad sensitivity",
            "精确触摸板触控灵敏度（Most/High/Medium/Low → AAPThreshold 0–3）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban lingmindu", "cmb")
        .aliases(&["触摸板灵敏度", "AAPThreshold", "touchpad sensitivity"])
        .tags(&["touchpad", "devices"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("most", "最灵敏", "Most sensitive"),
                opt("high", "高", "High sensitivity"),
                opt("medium", "中", "Medium sensitivity"),
                opt("low", "低", "Low sensitivity"),
            ],
        }, SettingValue::String("medium".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\AAPThreshold")
        .note("Native：写入 AAPThreshold（0/1/2/3）并回读。部分设备需注销后完全生效。")
        .source_hint("PrecisionTouchPad\\AAPThreshold")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_three_finger_tap",
            "触摸板三指轻击",
            "Touchpad three-finger tap",
            "三指轻击执行的操作（无/搜索/通知中心/播放暂停/中键）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban sanzhi qingji", "cmb")
        .aliases(&["三指轻击", "ThreeFingerTapEnabled", "three-finger tap"])
        .tags(&["touchpad", "devices", "gestures"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("nothing", "无", "Nothing"),
                opt("search", "打开搜索", "Open search"),
                opt("notification", "通知中心", "Notification center"),
                opt("play_pause", "播放/暂停", "Play/pause"),
                opt("middle", "中键单击", "Middle mouse button"),
            ],
        }, SettingValue::String("search".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\ThreeFingerTapEnabled")
        .note("Native：写入 ThreeFingerTapEnabled（0–4）并回读。立即生效可能依赖系统设置缓存；注册表路径已确认。")
        .source_hint("PrecisionTouchPad\\ThreeFingerTapEnabled")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_four_finger_tap",
            "触摸板四指轻击",
            "Touchpad four-finger tap",
            "四指轻击执行的操作（无/搜索/通知中心/播放暂停/中键）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban sizhi qingji", "cmb")
        .aliases(&["四指轻击", "FourFingerTapEnabled", "four-finger tap"])
        .tags(&["touchpad", "devices", "gestures"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("nothing", "无", "Nothing"),
                opt("search", "打开搜索", "Open search"),
                opt("notification", "通知中心", "Notification center"),
                opt("play_pause", "播放/暂停", "Play/pause"),
                opt("middle", "中键单击", "Middle mouse button"),
            ],
        }, SettingValue::String("notification".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\FourFingerTapEnabled")
        .note("Native：写入 FourFingerTapEnabled（0–4）并回读。自定义手势值 65535 回读为 notification 以外的原值展示为 nothing 以外需保留；本项不写自定义。")
        .source_hint("PrecisionTouchPad\\FourFingerTapEnabled")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_three_finger_swipe",
            "触摸板三指滑动",
            "Touchpad three-finger swipe",
            "三指滑动手势：无 / 切换应用与显示桌面 / 切换桌面与显示桌面 / 更改音频和音量",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban sanzhi huadong", "cmb")
        .aliases(&["三指滑动", "ThreeFingerSlideEnabled", "three-finger swipe"])
        .tags(&["touchpad", "devices", "gestures"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("nothing", "无", "Nothing"),
                opt("switch_apps", "切换应用并显示桌面", "Switch apps and show desktop"),
                opt("switch_desktops", "切换桌面并显示桌面", "Switch desktops and show desktop"),
                opt("audio", "更改音频和音量", "Change audio and volume"),
            ],
        }, SettingValue::String("switch_apps".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\ThreeFingerSlideEnabled")
        .note("Native：写入 ThreeFingerSlideEnabled（0–3）并回读。单方向自定义手势不在本项。")
        .source_hint("PrecisionTouchPad\\ThreeFingerSlideEnabled")
        .build(),

        ItemBuilder::new(
            "devices.touchpad_four_finger_swipe",
            "触摸板四指滑动",
            "Touchpad four-finger swipe",
            "四指滑动手势：无 / 切换应用与显示桌面 / 切换桌面与显示桌面 / 更改音频和音量（与三指滑动同枚举）",
            BluetoothAndDevices, "触摸板", "Touchpad",
        )
        .pinyin("chumo ban sizhi huadong", "cmb")
        .aliases(&["四指滑动", "FourFingerSlideEnabled", "four-finger swipe"])
        .tags(&["touchpad", "devices", "gestures"])
        .uri("ms-settings:devices-touchpad")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("nothing", "无", "Nothing"),
                opt("switch_apps", "切换应用并显示桌面", "Switch apps and show desktop"),
                opt("switch_desktops", "切换桌面并显示桌面", "Switch desktops and show desktop"),
                opt("audio", "更改音频和音量", "Change audio and volume"),
            ],
        }, SettingValue::String("switch_desktops".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad\FourFingerSlideEnabled")
        .note("Native：写入 FourFingerSlideEnabled（0–3）并回读。枚举与三指滑动一致（设置 UI 同组选项）。")
        .source_hint("PrecisionTouchPad\\FourFingerSlideEnabled")
        .build(),

        ItemBuilder::new(
            "devices.usb_uri",
            "USB 设置",
            "USB",
            "USB 电池节约等",
            BluetoothAndDevices, "USB", "USB",
        )
        .pinyin("usb shezhi", "usb")
        .aliases(&["USB"])
        .uri("ms-settings:usb")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKLM power settings USB selective suspend (USB\HUB\SUSPEND)")
        .note("应用内开关 USB 选择性暂停相关电源设置")
        .source_hint("USB selective suspend")
        .build(),

        ItemBuilder::new(
            "devices.cameras_uri",
            "相机",
            "Cameras",
            "已安装相机与隐私相关入口",
            BluetoothAndDevices, "相机", "Cameras",
        )
        .pinyin("xiangji shexiangtou", "xj")
        .aliases(&["相机", "摄像头"])
        .uri("ms-settings:camera")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU ConsentStore\webcam Value + 相机帧服务器相关; 详细相机页面可回落系统")
        .note("应用内总开关与隐私相机权限联动可读；逐相机特效页可回落系统")
        .source_hint("Camera privacy / ConsentStore")
        .build(),

        ItemBuilder::new(
            "devices.printers_add_by_ip",
            "按 IP / 主机名添加打印机",
            "Add printer by IP / hostname",
            "按 TCP/IP 或主机名真实添加打印机端口与队列（需确认；失败返回错误）",
            BluetoothAndDevices, "打印机和扫描仪", "Printers & scanners",
        )
        .pinyin("tianjia dayinji ip", "tjdyj")
        .aliases(&["添加打印机", "IP打印机", "网络打印机", "按IP添加"])
        .tags(&["devices", "printers", "advanced"])
        .status(Managed).risk(Medium).perm(Admin).advanced()
        .control(SettingControl::Text { placeholder: "192.168.1.50 或 printer.local".into() }, SettingValue::String(String::new()))
        .hint("Add-PrinterPort + Add-Printer; verified via EnumPrintersW")
        .note("Managed：PowerShell 添加后用 EnumPrinters 校验；不写 Rudderset 面包屑")
        .build(),

        ItemBuilder::new(
            "devices.autoplay_uri",
            "自动播放",
            "AutoPlay",
            "应用内开关：插入可移动媒体时是否启用自动播放",
            BluetoothAndDevices, "自动播放", "AutoPlay",
        )
        .pinyin("zidong bofang", "zdbf")
        .aliases(&["自动播放", "autoplay"])
        .tags(&["devices"])
        .uri("ms-settings:autoplay")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers\DisableAutoplay")
        .build(),

        // --- Network ---
        ItemBuilder::new(
            "network.ethernet_uri",
            "以太网",
            "Ethernet",
            "有线网络连接属性",
            NetworkAndInternet, "以太网", "Ethernet",
        )
        .pinyin("yitaiwang youxian", "ytw")
        .aliases(&["以太网", "有线网络", "ethernet"])
        .uri("ms-settings:network-ethernet")
        .status(Managed).risk(High).perm(Admin).recoverable(true)
        .control(SettingControl::Text { placeholder: "refresh 或 dhcp:<适配器> / static:<适配器>|<IP>|<掩码>[|<网关>[|<DNS>]]".into() }, SettingValue::String("refresh".into()))
        .hint(r"netsh interface ipv4 set address/dnsservers")
        .note("Managed：netsh 设置 DHCP/静态 IPv4 与 DNS；需管理员。失败会报错，不会假装成功。")
        .source_hint("适配器枚举")
        .build(),

        ItemBuilder::new(
            "network.dialup_uri",
            "拨号连接",
            "Dial-up",
            "只读列出本机 RAS 拨号条目（启发式排除 VPN 名称）；连接/创建复杂凭据仍用系统网络页",
            NetworkAndInternet, "拨号", "Dial-up",
        )
        .pinyin("bohao lianjie", "bh")
        .aliases(&["拨号", "dial-up", "dialup", "调制解调器"])
        .uri("ms-settings:network-dialup")
        .status(Managed).risk(Medium).perm(User).recoverable(true)
        .control(SettingControl::Text { placeholder: "refresh 或 connect:<名称> / hangup:<名称> / disconnect".into() }, SettingValue::String("refresh".into()))
        .hint(r"RasDialW / RasHangUpW on non-VPN RAS entries")
        .note("Managed：RAS 连接/断开已有拨号条目；交互式新建仍用系统页。")
        .source_hint("RAS phonebook")
        .build(),

        ItemBuilder::new(
            "network.airplane_mode",
            "飞行模式",
            "Airplane mode",
            "一键关闭无线电台",
            NetworkAndInternet, "飞行模式", "Airplane mode",
        )
        .pinyin("feixing moshi", "fxms")
        .aliases(&["飞行模式", "airplane"])
        .uri("ms-settings:network-airplanemode")
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint("IRadioManager Get/SetSystemRadioState + SystemRadioState verify")
        .note("Managed：IRadioManager COM 切换飞行模式并回读验证；SystemRadioState 作辅助来源")
        .build(),

        ItemBuilder::new(
            "network.mobile_hotspot",
            "移动热点",
            "Mobile hotspot",
            "通过 WinRT NetworkOperatorTetheringManager 开启或关闭移动热点，并回读运行状态",
            NetworkAndInternet, "移动热点", "Mobile hotspot",
        )
        .pinyin("yidong redian", "ydrd")
        .aliases(&["热点", "mobile hotspot", "network.mobile_hotspot_uri"])
        .uri("ms-settings:network-mobilehotspot")
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"NetworkOperatorTetheringManager Start/StopTetheringAsync + TetheringOperationalState verify")
        .note("Managed：WinRT 开关并回读；能力受限时拒绝伪装成功。系统页仅作 URI 元数据后备，不作本项实现")
        .source_hint("Windows.Networking.NetworkOperators.NetworkOperatorTetheringManager")
        .build(),

        ItemBuilder::new(
            "network.adapter_advanced",
            "网卡协议绑定",
            "NIC protocol bindings",
            "应用内列举并开关适配器 IPv4/IPv6 等协议绑定，并可设置全局 IPv6 DisabledComponents 偏好",
            NetworkAndInternet, "高级网络设置", "Advanced network settings",
        )
        .pinyin("wangka xieyi bangding", "wkxy")
        .aliases(&["网卡高级", "ncpa.cpl", "IPv6", "IPv4", "QoS", "绑定", "ms_tcpip", "ms_tcpip6"])
        .tags(&["network", "advanced"])
        .status(Managed).risk(High).perm(Admin).advanced()
        .control(SettingControl::Action { action_label: "刷新绑定".to_string() }, SettingValue::String("refresh".to_string()))
        .hint(r"Get/Enable/Disable-NetAdapterBinding + HKLM\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters\DisabledComponents")
        .note("Managed：bind:<适配器>:<组件>:<on|off> 与 ipv6_enabled/disabled 回读验证；驱动专有属性仍可能需 ncpa.cpl")
        .requires_restart()
        .build(),

        ItemBuilder::new(
            "network.ipv6_enabled",
            "启用 IPv6（全局偏好）",
            "IPv6 preference",
            "控制 IPv6 组件启用偏好（需管理员；具体适配器绑定见网卡高级）",
            NetworkAndInternet, "高级网络设置", "Advanced network settings",
        )
        .pinyin("qiyong ipv6", "ipv6")
        .aliases(&["IPv6", "关闭IPv6"])
        .status(Managed).risk(High).perm(Admin).advanced()
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"DisabledComponents / adapter bindings")
        .requires_restart()
        .policy_may_lock()
        .source_hint("系统/策略；改后可能需重启")
        .build(),

        ItemBuilder::new(
            "network.firewall_uri",
            "Windows 安全中心防火墙",
            "Windows Firewall",
            "防火墙与网络保护入口",
            NetworkAndInternet, "高级网络设置", "Advanced network settings",
        )
        .pinyin("fanghuoqiang", "fhq")
        .aliases(&["防火墙", "firewall"])
        .uri("ms-settings:windowsdefender")
        .status(Native).risk(High).perm(Admin)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\*\EnableFirewall")
        .note("应用内开关域/专用/公用配置文件防火墙；完整规则编辑仍建议安全中心")
        .source_hint("Windows Firewall profiles")
        .build(),

        ItemBuilder::new(
            "network.dns_custom",
            "自定义 DNS（改 DNS）",
            "Custom DNS",
            "为活动连接设置首选/备用 DNS；支持口语「改 DNS」搜索直达",
            NetworkAndInternet, "高级网络设置", "Advanced network settings",
        )
        .pinyin("zidingyi dns gai dns", "dns")
        .aliases(&["改 DNS", "自定义DNS", "1.1.1.1", "114DNS", "DNS"])
        .tags(&["network", "quick"])
        .status(Managed).risk(Medium).perm(Admin)
        .control(SettingControl::Select {
            options: vec![
                opt("dhcp", "自动（DHCP）", "Automatic (DHCP)"),
                opt("cloudflare", "Cloudflare 1.1.1.1", "Cloudflare"),
                opt("google", "Google 8.8.8.8", "Google"),
                opt("aliyun", "阿里 DoH/公共 DNS", "Aliyun"),
                opt("custom", "自定义 DNS…", "Custom DNS"),
            ],
        }, SettingValue::String("dhcp".into()))
        .hint("Set-DnsClientServerAddress / iphlpapi; custom:v4[,v4];v6:v6[,v6]")
        .source_hint("适配器配置；策略可锁定")
        .policy_may_lock()
        .build(),

        // --- Personalization extras ---
        ItemBuilder::new(
            "personalization.colors_accent_uri",
            "系统强调色",
            "Accent color",
            "应用内设置 Windows 强调色（#RRGGBB）",
            Personalization, "颜色", "Colors",
        )
        .pinyin("qiangdiao se", "qds")
        .aliases(&["强调色", "主题色", "accent", "个性颜色"])
        .tags(&["personalization", "quick"])
        .uri("ms-settings:colors")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Text { placeholder: "#0078D4".into() }, SettingValue::String("#0078D4".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\DWM\AccentColor / ColorizationColor")
        .build(),


        ItemBuilder::new(
            "personalization.auto_accent_color",
            "从我的背景自动选择强调色",
            "Automatically pick an accent color from my background",
            "根据当前桌面背景自动选取系统强调色",
            Personalization, "颜色", "Colors",
        )
        .pinyin("zidong qiangdiao se beijing", "zdqd")
        .aliases(&["自动强调色", "从背景取色", "AutoColorization", "accent from background"])
        .tags(&["personalization", "colors"])
        .uri("ms-settings:colors")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Control Panel\Desktop\AutoColorization")
        .note("Native：写入 AutoColorization 并回读。手动强调色见 personalization.colors_accent_uri。")
        .source_hint("Desktop\\AutoColorization")
        .build(),


        ItemBuilder::new(
            "personalization.themes_uri",
            "主题",
            "Themes",
            "主题包、对比主题",
            Personalization, "主题", "Themes",
        )
        .pinyin("zhuti", "zt")
        .aliases(&["主题", "themes"])
        .uri("ms-settings:themes")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Text { placeholder: r"C:\Windows\Resources\Themes\aero.theme".into() }, SettingValue::String("".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\CurrentTheme + open theme file")
        .source_hint("CurrentTheme")
        .build(),

        ItemBuilder::new(
            "personalization.desktop_icon_this_pc",
            "桌面图标：此电脑",
            "Desktop icon: This PC",
            "在桌面上显示或隐藏「此电脑」图标",
            Personalization, "主题", "Themes",
        )
        .pinyin("zhuomian tubiao ci diannao", "zmtb")
        .aliases(&["此电脑图标", "我的电脑", "This PC desktop icon"])
        .tags(&["desktop", "icons", "personalization"])
        .uri("ms-settings:themes")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU...HideDesktopIconsNewStartPanel{20D04FE0-3AEA-1069-A2D8-08002B30309D} (0=show,1=hide)")
        .note("Native：写入 NewStartPanel+ClassicStartMenu 并回读；SHChangeNotify 刷新桌面。")
        .source_hint("HideDesktopIcons This PC CLSID")
        .build(),

        ItemBuilder::new(
            "personalization.desktop_icon_user_files",
            "桌面图标：用户文件",
            "Desktop icon: User's files",
            "在桌面上显示或隐藏「用户文件」文件夹图标",
            Personalization, "主题", "Themes",
        )
        .pinyin("zhuomian tubiao yonghu wenjian", "zmyh")
        .aliases(&["用户文件夹图标", "个人文件夹", "User's Files desktop"])
        .tags(&["desktop", "icons"])
        .uri("ms-settings:themes")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU...HideDesktopIconsNewStartPanel{59031a47-3f72-44a7-89c5-5595fe6b30ee}")
        .note("Native：写入并回读 HideDesktopIcons；对应主题页「桌面图标设置」。")
        .source_hint("HideDesktopIcons User's Files CLSID")
        .build(),

        ItemBuilder::new(
            "personalization.desktop_icon_network",
            "桌面图标：网络",
            "Desktop icon: Network",
            "在桌面上显示或隐藏「网络」图标",
            Personalization, "主题", "Themes",
        )
        .pinyin("zhuomian tubiao wangluo", "zmwl")
        .aliases(&["网络图标", "Network desktop icon"])
        .tags(&["desktop", "icons"])
        .uri("ms-settings:themes")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU...HideDesktopIconsNewStartPanel{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}")
        .note("Native：写入并回读 HideDesktopIcons。")
        .source_hint("HideDesktopIcons Network CLSID")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_8(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "personalization.desktop_icon_recycle_bin",
            "桌面图标：回收站",
            "Desktop icon: Recycle Bin",
            "在桌面上显示或隐藏「回收站」图标",
            Personalization, "主题", "Themes",
        )
        .pinyin("zhuomian tubiao huishouzhan", "zmhs")
        .aliases(&["回收站图标", "Recycle Bin desktop"])
        .tags(&["desktop", "icons", "quick"])
        .uri("ms-settings:themes")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU...HideDesktopIconsNewStartPanel{645FF040-5081-101B-9F08-00AA002F954E}")
        .note("Native：写入并回读 HideDesktopIcons；默认通常为显示。")
        .source_hint("HideDesktopIcons Recycle Bin CLSID")
        .build(),

        ItemBuilder::new(
            "personalization.desktop_icon_control_panel",
            "桌面图标：控制面板",
            "Desktop icon: Control Panel",
            "在桌面上显示或隐藏「控制面板」图标",
            Personalization, "主题", "Themes",
        )
        .pinyin("zhuomian tubiao kongzhi mianban", "zmkz")
        .aliases(&["控制面板图标", "Control Panel desktop"])
        .tags(&["desktop", "icons"])
        .uri("ms-settings:themes")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU...HideDesktopIconsNewStartPanel{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}")
        .note("Native：写入并回读 HideDesktopIcons。")
        .source_hint("HideDesktopIcons Control Panel CLSID")
        .build(),

        ItemBuilder::new(
            "personalization.start_uri",
            "开始菜单显示最近打开的项目",
            "Start",
            "开始菜单磁贴/推荐布局",
            Personalization, "开始", "Start",
        )
        .pinyin("kaishi caidan", "kscd")
        .aliases(&["开始菜单", "start menu", "最近打开的项目", "最近使用的文件", "Jump Lists", "Start_TrackDocs"])
        .uri("ms-settings:personalization-start")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_TrackDocs")
        .note("应用内对应 Start_TrackDocs（最近打开的项目），不是完整开始菜单布局编辑器")
        .source_hint("Start_TrackDocs")
        .build(),

        ItemBuilder::new(
            "personalization.start_show_recommendations",
            "开始菜单显示建议/推荐",
            "Show recommendations in Start",
            "关闭开始菜单中的建议应用与文件（去广告/推荐）",
            Personalization, "开始", "Start",
        )
        .pinyin("kaishi tuijian jianyi", "kstj")
        .aliases(&["关闭推荐", "开始菜单推荐", "去广告"])
        .tags(&["privacy", "quick", "no-ads"])
        .uri("ms-settings:personalization-start")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_IrisRecommendations")
        .source_hint("用户设置")
        .note("设置内不推销：默认偏向关闭推荐")
        .build(),

        ItemBuilder::new(
            "personalization.start_show_most_used",
            "开始菜单显示最常用的应用",
            "Show most used apps in Start",
            "在开始菜单中显示最常用应用列表（Start\\ShowFrequentList；不是 Start_TrackProgs）",
            Personalization, "开始", "Start",
        )
        .pinyin("kaishi caidan zui changyong yingyong", "kscd")
        .aliases(&["最常用应用", "常用应用", "ShowFrequentList", "most used apps"])
        .tags(&["start", "personalization"])
        .uri("ms-settings:personalization-start")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Start\ShowFrequentList")
        .note("Native：写入 Start\\ShowFrequentList 并回读。Win11 用户开关；Start_TrackProgs 是另一套（应用启动跟踪/旧版），本项不再误用。")
        .source_hint(r"Start\ShowFrequentList")
        .build(),



        ItemBuilder::new(
            "personalization.start_show_recently_added",
            "开始菜单显示最近添加的应用",
            "Show recently added apps in Start",
            "在开始菜单中显示最近安装的应用",
            Personalization, "开始", "Start",
        )
        .pinyin("kaishi caidan zuijin tianjia yingyong", "kscd")
        .aliases(&["最近添加的应用", "ShowRecentList", "recently added apps", "最近添加"])
        .tags(&["start", "personalization"])
        .uri("ms-settings:personalization-start")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Start\ShowRecentList")
        .note("Native：写入 Start\\ShowRecentList 并回读。这是用户级开关，不是 HideRecentlyAddedApps 策略键；最常用应用见 start_show_most_used。")
        .source_hint("Start\\ShowRecentList")
        .build(),

        ItemBuilder::new(
            "personalization.start_show_recent_section",
            "开始菜单显示最近的部分",
            "Show recent section in Start",
            "显示开始菜单「推荐/最近」区域（Start\\ShowRecentSection）",
            Personalization, "开始", "Start",
        )
        .pinyin("kaishi caidan zuijin bufen", "kscd")
        .aliases(&["最近的部分", "推荐部分", "ShowRecentSection", "recommended section", "最近部分"])
        .tags(&["start", "personalization"])
        .uri("ms-settings:personalization-start")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Start\ShowRecentSection")
        .note("Native：写入 Start\\ShowRecentSection 并回读。与最近添加(ShowRecentList)、最常用(ShowFrequentList)分开。")
        .source_hint(r"Start\ShowRecentSection")
        .build(),


        ItemBuilder::new(
            "personalization.dynamic_lighting_uri",
            "动态光效",
            "Dynamic lighting",
            "RGB 设备动态光效",
            Personalization, "动态光效", "Dynamic lighting",
        )
        .pinyin("dongtai guangxiao", "dtgx")
        .aliases(&["动态光效", "RGB"])
        .uri("ms-settings:dynamiclighting")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Lighting\AmbientLightingEnabled")
        .source_hint("AmbientLightingEnabled")
        .build(),

        // --- Apps ---
        ItemBuilder::new(
            "apps.optional_features",
            "可选功能",
            "Optional features",
            "添加/移除可选功能（语言包、RSAT 等）",
            Apps, "可选功能", "Optional features",
        )
        .pinyin("kexuan gongneng", "kxgn")
        .aliases(&["可选功能", "optional features"])
        .uri("ms-settings:optionalfeatures")
        .status(Managed).risk(Medium).perm(Admin)
        .control(SettingControl::Action { action_label: "刷新可选功能列表".into() }, SettingValue::String("idle".into()))
        .hint(r"DISM / Get-WindowsOptionalFeature; 启用/禁用需确认且可回滚意向")
        .note("应用内列出可选功能；启用/禁用走受控工作流，不静默改系统")
        .source_hint("Optional Features")
        .build(),

        ItemBuilder::new(
            "apps.windows_features",
            "更多 Windows 功能（启用或关闭 Windows 功能）",
            "Turn Windows features on or off",
            "经典 optionalfeatures 组件（Hyper-V、.NET、WSL 相关组件等）",
            Apps, "可选功能", "Optional features",
        )
        .pinyin("windows gongneng hyperv wsl", "wgn")
        .aliases(&["Windows功能", "启用或关闭Windows功能", "Hyper-V", "optionalfeatures"])
        .status(Managed).risk(High).perm(Admin).advanced()
        .control(SettingControl::Action { action_label: "Refresh Windows features".into() }, SettingValue::String("refresh".into()))
        .hint("DISM / Enable-WindowsOptionalFeature — managed workflow, not a silent URI disguise")
        .note("建议项：设置里藏得很深且仍开旧窗口；此处单独高级入口并诚实标注")
        .requires_restart()
        .build(),

        ItemBuilder::new(
            "apps.offline_maps_uri",
            "离线地图",
            "Offline maps",
            "下载离线地图",
            Apps, "离线地图", "Offline maps",
        )
        .pinyin("lixian ditu", "lxdt")
        .aliases(&["离线地图"])
        .uri("ms-settings:maps")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SYSTEM\Maps\UpdateOnlyOnWifi / Maps auto-update")
        .source_hint("Maps UpdateOnlyOnWifi")
        .build(),

        ItemBuilder::new(
            "apps.video_playback",
            "视频播放",
            "Video playback",
            "应用内开关自动增强视频、HDR 流媒体与允许低分辨率以节省带宽",
            Apps, "视频播放", "Video playback",
        )
        .pinyin("shipin bofang", "spbf")
        .aliases(&["视频播放", "自动增强视频", "HDR 流媒体", "video playback", "低分辨率视频"])
        .uri("ms-settings:videoplayback")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Action { action_label: "刷新视频播放设置".into() }, SettingValue::String("refresh".into()))
        .hint(r"HKCU VideoSettings / GraphicsSettings probes")
        .note("Managed：真实写入 VideoSettings；编解码器商店等仍可回落系统页")
        .source_hint("VideoSettings registry")
        .build(),

        ItemBuilder::new(
            "apps.apps_for_websites_uri",
            "网站应用",
            "Apps for websites",
            "链接打开方式",
            Apps, "高级应用设置", "Advanced app settings",
        )
        .pinyin("wangzhan yingyong", "wzyy")
        .aliases(&["网站应用"])
        .uri("ms-settings:appsforwebsites")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("handlers".into()))
        .hint(r"HKCU AppUrlAssociations / 网站应用处理程序只读列表")
        .note("ReadOnly：真实枚举网站应用/协议关联；写入受保护 UserChoice 时仍回落系统页")
        .source_hint("App URL associations")
        .build(),

        // --- Accounts ---
        ItemBuilder::new(
            "accounts.local_account_path",
            "本地账户入口强调（Rudderset 界面偏好）",
            "Local account emphasis (Rudderset preference)",
            "仅影响 Rudderset「你的信息」页如何突出本地账户入口；不修改 Windows 账户策略，也不强制或关闭微软账户向导",
            Accounts, "你的信息", "Your info",
        )
        .pinyin("bendi zhanghu jiemian pianhao", "bdzh")
        .aliases(&["本地账户", "微软账户", "离线账户", "账户入口强调"])
        .status(AppPreference).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("local_visible", "突出本地账户选项", "Emphasize local account"),
                opt("microsoft_default", "微软账户引导（系统默认观感）", "Microsoft account guided look"),
            ],
        }, SettingValue::String("local_visible".into()))
        .hint(r"HKCU\Software\Rudderset\LocalAccountEmphasis（仅应用界面偏好）")
        .note("APP_PREFERENCE：写入 Rudderset 自有配置并回读验证；不是 Windows 账户策略，也不计入 Native Windows 设置")
        .source_hint("Rudderset 界面偏好")
        .build(),

        ItemBuilder::new(
            "accounts.family_uri",
            "家庭选项",
            "Family",
            "只读列出本机用户与家庭安全相关线索；儿童/家庭组云向导仍打开系统页",
            Accounts, "家庭", "Family",
        )
        .pinyin("jiating xuanxiang", "jt")
        .aliases(&["家庭", "儿童账户", "家庭选项"])
        .uri("ms-settings:otherusers")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("family: probing".into()))
        .hint(r"NetUserEnum / local accounts; Family Safety cloud wizard remains system page")
        .note("ReadOnly：应用内只读摘要；添加儿童账户/家庭组仍走系统在线向导")
        .source_hint("本地用户枚举")
        .build(),

        ItemBuilder::new(
            "accounts.work_school_uri",
            "访问工作或学校",
            "Access work or school",
            "Azure AD / 工作账户连接",
            Accounts, "访问工作或学校", "Access work or school",
        )
        .pinyin("gongzuo xuexiao zhanghu", "gzxx")
        .aliases(&["工作或学校", "Azure AD"])
        .uri("ms-settings:workplace")
        .status(StatusReadOnly).risk(Medium).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("not_joined".into()))
        .hint(r"dsregcmd / Azure AD join status — 只读; 加入向导必须系统页")
        .note("ReadOnly：真实读取 Azure AD / 域 / 工作区加入状态；加入与退出向导仍走系统页")
        .source_hint("Workplace join status")
        .build(),

        ItemBuilder::new(
            "accounts.windows_backup_uri",
            "Windows 备份",
            "Windows backup",
            "OneDrive 备份设置",
            Accounts, "Windows 备份", "Windows backup",
        )
        .pinyin("windows beifen", "bf")
        .aliases(&["备份", "OneDrive备份"])
        .uri("ms-settings:backup")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("backup".into()))
        .hint("OneDrive UserFolder + WindowsBackup key; manage via ms-settings:backup")
        .note("ReadOnly：只读探测；管理与还原向导保留系统页")
        .build(),

        // --- Time & Language ---
        ItemBuilder::new(
            "time.region_uri",
            "区域与区域格式",
            "Region",
            "国家/地区与区域格式",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("quyu geshi", "qy")
        .aliases(&["区域", "国家地区"])
        .uri("ms-settings:regionformatting")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Text { placeholder: "zh-CN".into() }, SettingValue::String("zh-CN".into()))
        .hint(r"HKCU\Control Panel\International\LocaleName")
        .source_hint("LocaleName")
        .build(),

        ItemBuilder::new(
            "time.typing_uri",
            "在物理键盘上键入时显示文本建议",
            "Show text suggestions when typing on the physical keyboard",
            "硬件键盘文本预测 / 建议（不是打开系统输入页的跳转）",
            TimeAndLanguage, "输入", "Typing",
        )
        .pinyin("wuli jianpan wenben jianyi", "wljp")
        .aliases(&["文本建议", "输入建议", "硬件键盘建议", "EnableHwkbTextPrediction", "text suggestions", "text prediction", "物理键盘建议", "输入"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Input\Settings\EnableHwkbTextPrediction")
        .note("Native：写入 EnableHwkbTextPrediction 并回读。历史 id 仍为 time.typing_uri，语义为文本建议开关而非 URI 跳转。")
        .source_hint(r"Input\Settings\EnableHwkbTextPrediction")
        .build(),

        ItemBuilder::new(
            "time.typing_multilingual_suggestions",
            "多语言文本建议",
            "Multilingual text suggestions",
            "根据语言偏好在硬件键盘键入时显示多语言文本建议（Input\\Settings\\MultilingualEnabled）",
            TimeAndLanguage, "输入", "Typing",
        )
        .pinyin("duoyuyan wenben jianyi", "dyyjy")
        .aliases(&["多语言建议", "MultilingualEnabled", "multilingual text suggestions"])
        .tags(&["input", "typing"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Input\Settings\MultilingualEnabled")
        .note("Native：写入 MultilingualEnabled 并回读。需先开启硬件键盘文本建议（time.typing_uri）。")
        .source_hint(r"Input\Settings\MultilingualEnabled")
        .build(),

        ItemBuilder::new(
            "time.typing_space_after_suggestion",
            "选择文本建议后自动添加空格",
            "Add a space after I choose a text suggestion",
            "在硬件键盘上选定候选建议词后自动插入空格（TabletTip\\1.7\\EnableHwkbInsertSpace）",
            TimeAndLanguage, "输入", "Typing",
        )
        .pinyin("xuanze wenben jianyi zidong kongge", "xzwkg")
        .aliases(&["建议后添加空格", "EnableHwkbInsertSpace", "space after suggestion"])
        .tags(&["input", "typing"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\TabletTip\1.7\EnableHwkbInsertSpace")
        .note("Native：写入 EnableHwkbInsertSpace 并回读。")
        .source_hint(r"TabletTip\1.7\EnableHwkbInsertSpace")
        .build(),

        // --- Gaming ---
        ItemBuilder::new(
            "gaming.captures_uri",
            "截图与游戏剪辑",
            "Captures",
            "游戏栏捕获设置",
            Gaming, "截图", "Captures",
        )
        .pinyin("jietu youxi jianji", "jt")
        .aliases(&["游戏截图", "captures"])
        .uri("ms-settings:gaming-gamedvr")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\HistoricalCaptureEnabled")
        .source_hint("GameDVR HistoricalCaptureEnabled")
        .build(),

        ItemBuilder::new(
            "gaming.capture_audio",
            "游戏录制时录制音频",
            "Record audio when capturing",
            "使用游戏栏/截图录制时是否录制音频（GameDVR AudioCaptureEnabled）",
            Gaming, "截图", "Captures",
        )
        .pinyin("youxi luzhi yinpin", "yxlz")
        .aliases(&["录制音频", "AudioCaptureEnabled", "game capture audio"])
        .tags(&["gaming", "captures"])
        .uri("ms-settings:gaming-gamedvr")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\AudioCaptureEnabled")
        .note("Native：写入 AudioCaptureEnabled 并回读。与后台录制 HistoricalCaptureEnabled 分开。")
        .source_hint("GameDVR\\AudioCaptureEnabled")
        .build(),

        ItemBuilder::new(
            "gaming.capture_video_fps",
            "游戏录制视频帧率",
            "Game capture video frame rate",
            "选择游戏栏录制的视频帧率（30 fps 或 60 fps；GameDVR VideoEncodingFrameRateMode）",
            Gaming, "截图", "Captures",
        )
        .pinyin("youxi luzhi zhenlv fps", "yxlzf")
        .aliases(&["录制帧率", "30fps", "60fps", "VideoEncodingFrameRateMode", "video frame rate"])
        .tags(&["gaming", "captures"])
        .uri("ms-settings:gaming-gamedvr")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("30", "30 fps（默认）", "30 fps"),
                    opt("60", "60 fps", "60 fps"),
                ],
            },
            SettingValue::String("30".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\VideoEncodingFrameRateMode")
        .note("Native：写入 VideoEncodingFrameRateMode（0=30fps / 1=60fps）并回读。")
        .source_hint(r"GameDVR\VideoEncodingFrameRateMode")
        .build(),

        ItemBuilder::new(
            "gaming.capture_video_quality",
            "游戏录制视频质量",
            "Game capture video quality",
            "选择游戏栏录制的视频码率质量（标准或高；GameDVR VideoEncodingBitrateMode）",
            Gaming, "截图", "Captures",
        )
        .pinyin("youxi luzhi zhiliang", "yxlzz")
        .aliases(&["录制质量", "视频质量", "VideoEncodingBitrateMode", "video quality"])
        .tags(&["gaming", "captures"])
        .uri("ms-settings:gaming-gamedvr")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("standard", "标准（默认）", "Standard"),
                    opt("high", "高", "High"),
                ],
            },
            SettingValue::String("standard".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\VideoEncodingBitrateMode")
        .note("Native：写入 VideoEncodingBitrateMode（2=标准 / 1=高）并回读。")
        .source_hint(r"GameDVR\VideoEncodingBitrateMode")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_9(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "gaming.capture_mouse_cursor",
            "游戏录制时捕获鼠标光标",
            "Capture mouse cursor when recording a game",
            "使用游戏栏录制游戏视频时是否包含鼠标指针（GameDVR CursorCaptureEnabled）",
            Gaming, "截图", "Captures",
        )
        .pinyin("youxi luzhi buhuo shubiao", "yxlzs")
        .aliases(&["录制鼠标", "捕获光标", "CursorCaptureEnabled", "capture mouse cursor"])
        .tags(&["gaming", "captures"])
        .uri("ms-settings:gaming-gamedvr")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\CursorCaptureEnabled")
        .note("Native：写入 CursorCaptureEnabled（0/1）并回读。")
        .source_hint(r"GameDVR\CursorCaptureEnabled")
        .build(),

        ItemBuilder::new(
            "gaming.capture_max_duration",
            "游戏录制最大时长",
            "Max recording length for gaming captures",
            "设置单次游戏录制的最长持续时间（30 分钟 / 1 / 2 / 4 小时；REG_QWORD 100ns）",
            Gaming, "截图", "Captures",
        )
        .pinyin("youxi luzhi zuida shichang", "yxlzsc")
        .aliases(&["最大录制时长", "MaximumRecordLength", "max recording length"])
        .tags(&["gaming", "captures"])
        .uri("ms-settings:gaming-gamedvr")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("30m", "30 分钟", "30 minutes"),
                    opt("1h", "1 小时", "1 hour"),
                    opt("2h", "2 小时（默认）", "2 hours"),
                    opt("4h", "4 小时", "4 hours"),
                ],
            },
            SettingValue::String("2h".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\MaximumRecordLength (REG_QWORD 100ns)")
        .note("Native：以 REG_QWORD（100 纳秒单位）写入 MaximumRecordLength 并回读。")
        .source_hint(r"GameDVR\MaximumRecordLength")
        .build(),

        // --- Accessibility ---
        ItemBuilder::new(
            "accessibility.narrator_uri",
            "讲述人",
            "Narrator",
            "屏幕阅读器",
            Accessibility, "讲述人", "Narrator",
        )
        .pinyin("jiangshuren", "jsr")
        .aliases(&["讲述人", "narrator"])
        .uri("ms-settings:easeofaccess-narrator")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Narrator\Running / Win+Ctrl+Enter")
        .source_hint("Narrator")
        .build(),

        ItemBuilder::new(
            "accessibility.narrator_speech_speed",
            "讲述人语速",
            "Narrator voice speed",
            "调整讲述人朗读速度（0–20，默认 10）",
            Accessibility, "讲述人", "Narrator",
        )
        .pinyin("jiangshuren yusu", "jsrys")
        .aliases(&["讲述人速度", "SpeechSpeed", "narrator speed"])
        .tags(&["accessibility", "narrator"])
        .uri("ms-settings:easeofaccess-narrator")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 0, max: 20, step: 1, unit: "".into() }, SettingValue::Int(10))
        .hint(r"HKCU\Software\Microsoft\Narrator\SpeechSpeed")
        .note("Native：写入 SpeechSpeed 并回读。正在运行的讲述人可能需重启后完全应用。")
        .source_hint("Narrator SpeechSpeed")
        .build(),

        ItemBuilder::new(
            "accessibility.narrator_speech_pitch",
            "讲述人音调",
            "Narrator voice pitch",
            "调整讲述人音调（0–20，默认 10）",
            Accessibility, "讲述人", "Narrator",
        )
        .pinyin("jiangshuren yindiao", "jsryd")
        .aliases(&["讲述人音高", "SpeechPitch", "narrator pitch"])
        .tags(&["accessibility", "narrator"])
        .uri("ms-settings:easeofaccess-narrator")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 0, max: 20, step: 1, unit: "".into() }, SettingValue::Int(10))
        .hint(r"HKCU\Software\Microsoft\Narrator\SpeechPitch")
        .note("Native：写入 SpeechPitch 并回读。")
        .source_hint("Narrator SpeechPitch")
        .build(),

        ItemBuilder::new(
            "accessibility.narrator_speech_volume",
            "讲述人音量",
            "Narrator voice volume",
            "调整讲述人音量（0–100，默认 100）",
            Accessibility, "讲述人", "Narrator",
        )
        .pinyin("jiangshuren yinliang", "jsryl")
        .aliases(&["讲述人音量", "SpeechVolume", "narrator volume"])
        .tags(&["accessibility", "narrator"])
        .uri("ms-settings:easeofaccess-narrator")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 0, max: 100, step: 5, unit: "%".into() }, SettingValue::Int(100))
        .hint(r"HKCU\Software\Microsoft\Narrator\NoRoam\SpeechVolume")
        .note("Native：写入 NoRoam\\SpeechVolume 并回读。")
        .source_hint("Narrator NoRoam SpeechVolume")
        .build(),

        ItemBuilder::new(
            "accessibility.narrator_autostart",
            "登录后启动讲述人",
            "Start Narrator after sign-in",
            "登录 Windows 后自动启动讲述人（Narrator\\NoRoam\\AutoStart）",
            Accessibility, "讲述人", "Narrator",
        )
        .pinyin("denglu hou qidong jiangshuren", "dljs")
        .aliases(&["讲述人自启", "AutoStart", "narrator start after login"])
        .tags(&["accessibility", "narrator"])
        .uri("ms-settings:easeofaccess-narrator")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Narrator\NoRoam\AutoStart")
        .note("Native：写入 AutoStart 并回读。登录前讲述人另有系统无障碍选项，不在此项。")
        .source_hint("Narrator NoRoam AutoStart")
        .build(),

        ItemBuilder::new(
            "accessibility.narrator_keyboard_shortcut",
            "讲述人键盘快捷方式",
            "Narrator keyboard shortcut",
            "允许用 Win+Ctrl+Enter 启动讲述人（WinEnterLaunchEnabled）",
            Accessibility, "讲述人", "Narrator",
        )
        .pinyin("jiangshuren jianpan kuaijie", "jsrjpkj")
        .aliases(&["讲述人快捷键", "WinEnterLaunchEnabled", "Win+Ctrl+Enter"])
        .tags(&["accessibility", "narrator"])
        .uri("ms-settings:easeofaccess-narrator")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Narrator\NoRoam\WinEnterLaunchEnabled")
        .note("Native：写入 WinEnterLaunchEnabled 并回读。")
        .source_hint("Narrator NoRoam WinEnterLaunchEnabled")
        .build(),

        ItemBuilder::new(
            "accessibility.narrator_verbosity",
            "讲述人详细程度",
            "Narrator verbosity level",
            "控制讲述人朗读控件与文本详情的级别（1–5；Narrator\\NoRoam\\UserVerbosityLevel）",
            Accessibility, "讲述人", "Narrator",
        )
        .pinyin("jiangshuren xiangxi chengdu", "jsrxx")
        .aliases(&["讲述人详略", "UserVerbosityLevel", "narrator verbosity"])
        .tags(&["accessibility", "narrator"])
        .uri("ms-settings:easeofaccess-narrator")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("1", "1 — 仅文本", "1 - Text only"),
                    opt("2", "2 — 部分控件详情（默认）", "2 - Some control details"),
                    opt("3", "3 — 全部控件详情", "3 - All control details"),
                    opt("4", "4 — 部分文本详情", "4 - Some text details"),
                    opt("5", "5 — 全部文本详情", "5 - All text details"),
                ],
            },
            SettingValue::String("2".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Narrator\NoRoam\UserVerbosityLevel")
        .note("Native：写入 UserVerbosityLevel（1–5）并回读。")
        .source_hint(r"Narrator\NoRoam\UserVerbosityLevel")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_uri",
            "放大镜",
            "Magnifier",
            "屏幕放大",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing", "fdj")
        .aliases(&["放大镜", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\RunningState")
        .source_hint("ScreenMagnifier")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_zoom",
            "放大镜缩放级别",
            "Magnifier zoom level",
            "设置放大镜默认缩放百分比（100–1600）",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing suofang", "fdjsf")
        .aliases(&["放大镜缩放", "Magnification", "magnifier zoom"])
        .tags(&["accessibility", "vision", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 100, max: 1600, step: 50, unit: "%".into() }, SettingValue::Int(200))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\Magnification")
        .note("Native：写入 Magnification 并回读。每监视器缩放（PerMonitorZoom）本轮不做。")
        .source_hint("ScreenMagnifier Magnification")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_follow_mouse",
            "放大镜跟随鼠标指针",
            "Magnifier follows mouse pointer",
            "全屏/停靠视图下放大镜是否跟随鼠标",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing gensui shubiao", "fdjgs")
        .aliases(&["跟随鼠标", "FollowMouse", "magnifier follow mouse"])
        .tags(&["accessibility", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\FollowMouse")
        .note("Native：写入 FollowMouse 并回读。")
        .source_hint("ScreenMagnifier FollowMouse")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_follow_focus",
            "放大镜跟随键盘焦点",
            "Magnifier follows keyboard focus",
            "放大镜是否跟随键盘焦点",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing gensui jianpan", "fdjgjp")
        .aliases(&["跟随焦点", "FollowFocus", "magnifier follow focus"])
        .tags(&["accessibility", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\FollowFocus")
        .note("Native：写入 FollowFocus 并回读。")
        .source_hint("ScreenMagnifier FollowFocus")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_follow_caret",
            "放大镜跟随文本插入点",
            "Magnifier follows text cursor",
            "放大镜是否跟随文本插入点（Caret）",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing gensui charu", "fdjgcr")
        .aliases(&["跟随插入点", "FollowCaret", "magnifier follow caret"])
        .tags(&["accessibility", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\FollowCaret")
        .note("Native：写入 FollowCaret 并回读。")
        .source_hint("ScreenMagnifier FollowCaret")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_follow_narrator",
            "放大镜跟随讲述人光标",
            "Magnifier follows Narrator cursor",
            "放大镜是否跟随讲述人光标",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing gensui jiangshuren", "fdjgjsr")
        .aliases(&["跟随讲述人", "FollowNarrator", "magnifier follow narrator"])
        .tags(&["accessibility", "magnifier", "narrator"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\FollowNarrator")
        .note("Native：写入 FollowNarrator 并回读。")
        .source_hint("ScreenMagnifier FollowNarrator")
        .build(),


        ItemBuilder::new(
            "accessibility.magnifier_view_mode",
            "放大镜视图",
            "Magnifier view",
            "全屏 / 镜头 / 停靠（ScreenMagnifier MagnificationMode）",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing shitu", "fdj")
        .aliases(&["放大镜视图", "MagnificationMode", "magnifier full screen", "lens", "docked"])
        .tags(&["accessibility", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("docked", "停靠", "Docked"),
                opt("fullscreen", "全屏", "Full screen"),
                opt("lens", "镜头", "Lens"),
            ],
        }, SettingValue::String("fullscreen".into()))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\MagnificationMode")
        .note("Native：写入 MagnificationMode（1=停靠/2=全屏/3=镜头）并回读。正在运行的放大镜可能需重启实例才切换视图。")
        .source_hint("ScreenMagnifier MagnificationMode")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_invert_colors",
            "放大镜反转颜色",
            "Invert colors while Magnifier is on",
            "开启放大镜时反色显示屏幕内容以提高对比度（ScreenMagnifier\\Invert）",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing fanzhuan yanse", "fdjfz")
        .aliases(&["放大镜反色", "Invert", "magnifier invert colors"])
        .tags(&["accessibility", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\Invert")
        .note("Native：写入 ScreenMagnifier\\Invert（0/1）并回读。")
        .source_hint(r"ScreenMagnifier\Invert")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_smooth_edges",
            "放大镜平滑图像和文本边缘",
            "Smooth edges of images and text (Magnifier)",
            "放大时启用位图平滑以减轻锯齿（ScreenMagnifier\\UseBitmapSmoothing）",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing pinghua bianyuan", "fdjph")
        .aliases(&["放大镜平滑", "UseBitmapSmoothing", "smooth edges magnifier"])
        .tags(&["accessibility", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\UseBitmapSmoothing")
        .note("Native：写入 ScreenMagnifier\\UseBitmapSmoothing（0/1）并回读。")
        .source_hint(r"ScreenMagnifier\UseBitmapSmoothing")
        .build(),

        ItemBuilder::new(
            "accessibility.color_filters",
            "颜色滤镜",
            "Color filters",
            "色盲模式等颜色滤镜",
            Accessibility, "颜色滤镜", "Color filters",
        )
        .pinyin("yanse lvjing", "yslj")
        .aliases(&["颜色滤镜", "色盲", "color filters"])
        .uri("ms-settings:easeofaccess-colorfilter")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\ColorFiltering\Active")
        .build(),

        ItemBuilder::new(
            "accessibility.color_filter_type",
            "颜色滤镜类型",
            "Color filter type",
            "选择灰度、反色或色盲模拟滤镜类型（FilterType）",
            Accessibility, "颜色滤镜", "Color filters",
        )
        .pinyin("yanse lvjing leixing", "ysljlx")
        .aliases(&["滤镜类型", "FilterType", "色盲类型", "deuteranopia", "protanopia", "tritanopia"])
        .tags(&["accessibility", "vision"])
        .uri("ms-settings:easeofaccess-colorfilter")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("greyscale", "灰度", "Greyscale"),
                opt("invert", "反色", "Invert"),
                opt("greyscale_inverted", "灰度反色", "Greyscale inverted"),
                opt("deuteranopia", "红色盲（Deuteranopia）", "Deuteranopia"),
                opt("protanopia", "绿色盲（Protanopia）", "Protanopia"),
                opt("tritanopia", "蓝色盲（Tritanopia）", "Tritanopia"),
            ],
        }, SettingValue::String("greyscale".into()))
        .hint(r"HKCU\Software\Microsoft\ColorFiltering\FilterType")
        .note("Native：写入 FilterType 并回读。是否立即作用于屏幕取决于滤镜是否已开启。")
        .source_hint("ColorFiltering FilterType")
        .build(),

        ItemBuilder::new(
            "accessibility.color_filter_hotkey",
            "颜色滤镜快捷键",
            "Color filters shortcut",
            "允许使用 Win+Ctrl+C 开关颜色滤镜",
            Accessibility, "颜色滤镜", "Color filters",
        )
        .pinyin("yanse lvjing kuaijiejian", "ysljkjj")
        .aliases(&["颜色滤镜热键", "HotkeyEnabled", "Win+Ctrl+C"])
        .tags(&["accessibility", "vision", "keyboard"])
        .uri("ms-settings:easeofaccess-colorfilter")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\ColorFiltering\HotkeyEnabled")
        .note("Native：写入 HotkeyEnabled 并回读。")
        .source_hint("ColorFiltering HotkeyEnabled")
        .build(),

        ItemBuilder::new(
            "accessibility.high_contrast_uri",
            "高对比度主题",
            "High contrast",
            "应用内开关高对比度模式",
            Accessibility, "对比度主题", "Contrast themes",
        )
        .pinyin("gao duibi du", "gdbd")
        .aliases(&["高对比度", "对比度主题", "high contrast"])
        .tags(&["accessibility"])
        .uri("ms-settings:easeofaccess-highcontrast")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Control Panel\Accessibility\HighContrast\Flags")
        .build(),

        ItemBuilder::new(
            "accessibility.voice_uri",
            "语音访问 / 语音输入",
            "Speech / Voice access",
            "探测语音访问组件；确认后可启动 VoiceAccess（安装与首次设置仍走系统语音页）",
            Accessibility, "语音", "Speech",
        )
        .pinyin("yuyin fangwen", "yy")
        .aliases(&["语音访问", "语音输入", "Voice Access", "speech"])
        .uri("ms-settings:speech")
        .status(Managed).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::Action { action_label: "启动语音访问".to_string() }, SettingValue::String("refresh".into()))
        .hint("VoiceAccess.exe / Appx VoiceAccess presence; start launches local binary when found")
        .note("Managed：refresh 只读探测；start 仅在本机找到 VoiceAccess 时启动。不假装完成系统语音安装向导。")
        .build(),

        // --- Privacy & Security ---
        ItemBuilder::new(
            "privacy.settings_suggestions",
            "在设置应用中显示建议内容",
            "Show suggestions in Settings",
            "关闭设置首页推销 Microsoft 365 / Xbox / OneDrive 等建议（无广告原则）",
            PrivacyAndSecurity, "常规", "General",
        )
        .pinyin("shezhi jianyi neirong guanggao", "szjy")
        .aliases(&["关闭设置推荐", "设置广告", "建议内容", "无广告"])
        .tags(&["privacy", "no-ads", "quick"])
        .uri("ms-settings:privacy-general")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-338393Enabled etc.")
        .source_hint("用户设置；更新后可能被重置")
        .note("建议项：设置内不要放广告；Rudderset 自身也不展示订阅推销")
        .build(),

        ItemBuilder::new(
            "privacy.app_launch_tracking",
            "允许 Windows 跟踪应用启动以改进开始和搜索结果",
            "Let Windows improve Start and search results by tracking app launches",
            "控制是否记录应用启动频率以用于开始菜单和搜索排序（Explorer\\Advanced\\Start_TrackProgs）",
            PrivacyAndSecurity, "常规", "General",
        )
        .pinyin("genzong yingyong qidong kaishi sousuo", "gzyy")
        .aliases(&["应用启动跟踪", "Start_TrackProgs", "app launch tracking"])
        .tags(&["privacy", "no-ads"])
        .uri("ms-settings:privacy-general")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_TrackProgs")
        .note("Native：写入 Start_TrackProgs（0/1）并回读。开始菜单「显示最常用的应用」独立使用 Start\\ShowFrequentList。")
        .source_hint(r"Explorer\Advanced\Start_TrackProgs")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_10(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "privacy.language_list_access",
            "允许网站通过访问语言列表提供本地相关内容",
            "Let websites show locally relevant content by accessing my language list",
            "控制网站是否可读取 Windows 首选语言列表（HttpAcceptLanguageOptOut，0=允许/1=关闭）",
            PrivacyAndSecurity, "常规", "General",
        )
        .pinyin("wangzhan fangwen yuyan liebiao", "wzyy")
        .aliases(&["语言列表访问", "HttpAcceptLanguageOptOut", "language list access"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-general")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Control Panel\International\User Profile\HttpAcceptLanguageOptOut")
        .note("Native：写入 HttpAcceptLanguageOptOut（0=允许/1=退出）并回读为开关语义。")
        .source_hint(r"User Profile\HttpAcceptLanguageOptOut")
        .build(),

        ItemBuilder::new(
            "privacy.location_uri",
            "位置",
            "Location",
            "位置服务总开关与应用权限",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("weizhi fuwu", "wz")
        .aliases(&["位置", "定位", "location"])
        .uri("ms-settings:privacy-location")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location\Value")
        .source_hint("ConsentStore location")
        .build(),

        ItemBuilder::new(
            "privacy.camera_permission_uri",
            "相机权限",
            "Camera privacy",
            "应用相机访问权限",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("xiangji quanxian", "xjqX")
        .aliases(&["相机权限", "摄像头权限"])
        .uri("ms-settings:privacy-webcam")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\webcam\Value")
        .source_hint("ConsentStore webcam")
        .build(),

        ItemBuilder::new(
            "privacy.microphone_uri",
            "麦克风权限",
            "Microphone privacy",
            "应用麦克风访问权限",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("maikefeng quanxian", "mkf")
        .aliases(&["麦克风", "microphone"])
        .uri("ms-settings:privacy-microphone")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone\Value")
        .source_hint("ConsentStore microphone")
        .build(),

        ItemBuilder::new(
            "privacy.find_my_device_uri",
            "查找我的设备",
            "Find my device",
            "设备定位查找",
            PrivacyAndSecurity, "Windows 安全中心", "Windows Security",
        )
        .pinyin("chazhao wode shebei", "czsb")
        .aliases(&["查找我的设备"])
        .uri("ms-settings:findmydevice")
        .status(Native).risk(Medium).perm(Admin)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Microsoft\Settings\FindMyDevice\LocationSyncEnabled")
        .source_hint("FindMyDevice")
        .build(),

        ItemBuilder::new(
            "privacy.device_encryption_uri",
            "设备加密 / BitLocker 状态",
            "Device encryption / BitLocker status",
            "只读查看设备加密状态摘要。启用/挂起/解密等破坏性操作保持门禁",
            PrivacyAndSecurity, "设备加密", "Device encryption",
        )
        .pinyin("shebei jiami bitlocker", "sbjm")
        .aliases(&["BitLocker", "设备加密", "磁盘加密"])
        .tags(&["privacy", "security", "advanced"])
        .status(StatusReadOnly).risk(Critical).perm(Admin).advanced()
        .control(SettingControl::ReadOnly, SettingValue::String("unknown".into()))
        .hint("manage-bde / Win32_EncryptableVolume — status read; mutate gated")
        .note("ReadOnly：manage-bde 查询卷转换状态；变更 BitLocker 仍需系统/控制面板且本应用不执行")
        .build(),

        ItemBuilder::new(
            "privacy.windows_security_uri",
            "Windows 安全中心",
            "Windows Security",
            "病毒和威胁防护等",
            PrivacyAndSecurity, "Windows 安全中心", "Windows Security",
        )
        .pinyin("windows anquan zhongxin", "aqzx")
        .aliases(&["Windows安全中心", "Defender"])
        .uri("ms-settings:windowsdefender")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Action { action_label: "刷新安全状态".into() }, SettingValue::String("idle".into()))
        .hint(r"WMI / Windows Defender status + SecurityHealth; 完整安全中心 UI 可回落系统")
        .note("应用内刷新并展示 Defender/安全健康摘要，不替代完整安全中心向导")
        .source_hint("Security health")
        .build(),

        ItemBuilder::new(
            "privacy.for_developers_uri",
            "开发人员模式",
            "Developer Mode",
            "应用内开关开发人员模式",
            System, "开发者选项", "For developers",
        )
        .pinyin("kaifa renyuan moshi", "kfry")
        .aliases(&["开发人员模式", "开发者选项", "Developer Mode"])
        .tags(&["privacy", "developers"])
        .uri("ms-settings:developers")
        .status(Native).risk(High).perm(Admin)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock\AllowDevelopmentWithoutDevLicense")
        .build(),

        // --- Windows Update: custom / indefinite pause (suggestion #71) ---
        ItemBuilder::new(
            "update.pause_updates",
            "暂停 Windows 更新",
            "Pause Windows updates",
            "自定义暂停时长，含永久暂停（直到手动恢复）。可恢复：关闭暂停即恢复更新检查",
            WindowsUpdate, "其他选项", "More options",
        )
        .pinyin("zanting gengxin yongjiu zanting", "ztgx")
        .aliases(&["暂停更新", "永久暂停更新", "停止更新", "pause updates", "永远不更新"])
        .tags(&["update", "quick"])
        .uri("ms-settings:windowsupdate")
        .status(Managed).risk(High).perm(Admin)
        .control(SettingControl::Select {
            options: vec![
                opt("off", "不暂停（正常更新）", "Not paused"),
                opt("7d", "暂停 7 天", "Pause 7 days"),
                opt("14d", "暂停 14 天", "Pause 14 days"),
                opt("35d", "暂停 35 天", "Pause 35 days"),
                opt("90d", "暂停 90 天", "Pause 90 days"),
                opt("indefinite", "永久暂停（直到手动恢复）", "Pause indefinitely"),
            ],
        }, SettingValue::String("off".into()))
        .hint(r"HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings Pause* + AU policy; indefinite uses recoverable local policy overlay")
        .source_hint("用户/本地策略；企业 MDM 可能强制")
        .policy_may_lock()
        .note("建议 #71：可自定义暂停时间；永久暂停=长窗口 Pause* + 可恢复的本地 AU\\NoAutoUpdate 覆盖；历史按 until= 恢复原结束时间")
        .build(),

        ItemBuilder::new(
            "update.pause_restore",
            "恢复已暂停的 Windows 更新",
            "Resume Windows updates",
            "清除暂停状态，立即恢复更新检查（与暂停成对，便于误操作恢复）",
            WindowsUpdate, "其他选项", "More options",
        )
        .pinyin("huifu gengxin quxiao zanting", "hfgx")
        .aliases(&["恢复更新", "取消暂停更新", "resume updates"])
        .tags(&["update"])
        .status(Managed).risk(Medium).perm(Admin)
        .control(SettingControl::Action { action_label: "立即恢复更新".to_string() }, SettingValue::String("ready".to_string()))
        .hint("Clear PauseFeatureUpdatesEndTime / PauseQualityUpdatesEndTime")
        .build(),

        ItemBuilder::new(
            "update.advanced_options_uri",
            "尽快获取最新更新",
            "Get the latest updates as soon as available",
            "开启后优先获取最新质量和功能更新（对应 WindowsUpdate UX IsExpedited；不是整页高级选项）",
            WindowsUpdate, "其他选项", "More options",
        )
        .pinyin("jinkuai huoqu zuixin gengxin", "jkhq")
        .aliases(&["尽快更新", "最新更新", "IsExpedited", "get the latest updates"])
        .uri("ms-settings:windowsupdate-options")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings\IsExpedited")
        .note("Native：仅 IsExpedited 开关并回读。可选更新见 update.optional_updates；重启通知见 update.restart_notifications。不把整页高级选项伪装成本项。")
        .source_hint("WindowsUpdate UX Settings\\IsExpedited")
        .build(),

        ItemBuilder::new(
            "update.restart_notifications",
            "更新重启通知",
            "Update restart notifications",
            "设备需要重启以完成更新时是否显示通知（Windows Update 高级选项中的重启通知）",
            WindowsUpdate, "其他选项", "More options",
        )
        .pinyin("gengxin chongqi tongzhi", "gxcq")
        .aliases(&["重启通知", "更新后重启提醒", "restart notifications"])
        .uri("ms-settings:windowsupdate-options")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings\RestartNotificationsAllowed2")
        .note("Native：写入 RestartNotificationsAllowed2 并回读")
        .source_hint("WindowsUpdate UX Settings")
        .build(),

        ItemBuilder::new(
            "update.get_latest_updates_asap",
            "在最新更新可用后立即获取（持续创新）",
            "Get the latest updates as soon as they're available (CI opt-in)",
            "开启 Win11 22H2+ 持续创新/非安全预览更新抢先获取（IsContinuousInnovationOptedIn；需管理员）",
            WindowsUpdate, "其他选项", "More options",
        )
        .pinyin("zuixin gengxin liji huoqu chixu chuangxin", "zxgx")
        .aliases(&["持续创新", "抢先更新", "IsContinuousInnovationOptedIn", "continuous innovation"])
        .tags(&["update"])
        .uri("ms-settings:windowsupdate")
        .status(Native).risk(Medium).perm(Admin).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings\IsContinuousInnovationOptedIn")
        .note("Native（Admin）：写入 IsContinuousInnovationOptedIn（0/1）并回读。与 IsExpedited（update.advanced_options_uri）不同。")
        .source_hint(r"WindowsUpdate UX Settings\IsContinuousInnovationOptedIn")
        .build(),

        ItemBuilder::new(
            "update.metered_download",
            "通过按流量计费的连接下载更新",
            "Download updates over metered connections",
            "允许 Windows Update 在按流量计费网络上自动下载更新（AllowAutoWindowsUpdateDownloadOverMeteredNetwork；需管理员）",
            WindowsUpdate, "高级选项", "Advanced options",
        )
        .pinyin("an liuliang jifei xiazai gengxin", "lljf")
        .aliases(&["按流量计费更新", "metered updates", "AllowAutoWindowsUpdateDownloadOverMeteredNetwork"])
        .tags(&["update", "network"])
        .uri("ms-settings:windowsupdate-options")
        .status(Native).risk(Medium).perm(Admin).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings\AllowAutoWindowsUpdateDownloadOverMeteredNetwork")
        .note("Native（Admin）：写入 AllowAutoWindowsUpdateDownloadOverMeteredNetwork（0/1）并回读。")
        .source_hint(r"WindowsUpdate UX Settings\AllowAutoWindowsUpdateDownloadOverMeteredNetwork")
        .build(),

        ItemBuilder::new(
            "update.history_uri",
            "更新历史记录",
            "Update history",
            "在应用内只读显示最近已安装的更新（WUA QueryHistory）",
            WindowsUpdate, "更新历史记录", "Update history",
        )
        .pinyin("gengxin lishi", "gxls")
        .aliases(&["更新历史"])
        .uri("ms-settings:windowsupdate-history")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("update_history: total=0; recent=(none); note=wua_queryhistory_readonly".into()))
        .hint(r"Microsoft.Update.Session QueryHistory — 只读")
        .note("ReadOnly：应用内展示 WUA QueryHistory；卸载等破坏性操作不在此执行；系统页仅作后备")
        .source_hint("Microsoft.Update.Session QueryHistory")
        .build(),

        // --- Advanced management extras ---
        ItemBuilder::new(
            "advanced.god_mode_note",
            "经典控制面板汇总入口说明",
            "Control Panel index",
            "在迁移完成前保留清晰的控制面板能力地图，不把入口藏起来（建议项）",
            AdvancedManagement, "控制面板地图", "Control Panel map",
        )
        .pinyin("kongzhi mianban", "kzmb")
        .aliases(&["控制面板", "control panel"])
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::None)
        .hint("Informational map only")
        .note("建议 #70：迁移完成前不要把控制面板藏到找不到")
        .build(),

        ItemBuilder::new(
            "advanced.windows_server_only_example",
            "仅 Windows Server 的角色与功能（本机不适用）",
            "Server Manager roles (N/A on client)",
            "在 Windows 11 客户端上标记为 UNSUPPORTED，避免假装可配置",
            AdvancedManagement, "控制面板地图", "Control Panel map",
        )
        .pinyin("fuwuqi juese", "fwq")
        .aliases(&["服务器管理器", "角色和功能"])
        .status(Unsupported).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::None)
        .hint("Unsupported on Windows 11 client editions")
        .build(),

        ItemBuilder::new(
            "advanced.cleanmgr",
            "磁盘清理",
            "Disk Cleanup",
            "应用内扫描并按类别清理临时文件、回收站、缩略图缓存、Windows 更新下载缓存与传递优化缓存",
            AdvancedManagement, "维护", "Maintenance",
        )
        .pinyin("cipan qingli", "cpql")
        .aliases(&["磁盘清理", "cleanmgr", "临时文件", "回收站"])
        .status(Managed).risk(Medium).perm(User).advanced()
        .control(SettingControl::Action { action_label: "扫描可清理空间".to_string() }, SettingValue::String("scan".to_string()))
        .hint("In-app scan & clean (%TEMP%, Windows\\Temp, SHQueryRecycleBinW/SHEmptyRecycleBinW, thumbcache, SoftwareDistribution\\Download, DeliveryOptimization)")
        .note("Managed：应用内直接计算各安全清理类别体积并按用户勾选清理（含确认流程与释放空间统计），不再跳转外部 cleanmgr。")
        .build(),

        // ======================== WIN11 IA COVERAGE PASS ========================
        // System: Focus, Display extras, Activation, Troubleshoot, Recovery, Phone
        ItemBuilder::new(
            "system.focus_assist",
            "专注助手 / 勿扰",
            "Focus assist / Do not disturb",
            "应用内直接切换勿扰模式（关闭 / 仅优先通知 / 仅闹钟），控制 Windows 通知弹窗与锁屏通知并回读验证",
            System, "专注", "Focus",
        )
        .pinyin("zhuanzhu zhushou wurrao", "zzzs")
        .aliases(&["专注助手", "勿扰", "focus assist", "do not disturb", "免打扰"])
        .tags(&["focus", "notifications", "quick"])
        .uri("ms-settings:quiethours")
        .status(Managed).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("off", "关闭（允许全部通知）", "Off (allow all notifications)"),
                    opt("priority", "仅优先通知（勿扰）", "Priority only (Do not disturb)"),
                    opt("alarms", "仅闹钟（静音全部通知）", "Alarms only (silence all)"),
                ],
            },
            SettingValue::String("off".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings (NOC_GLOBAL_SETTING_TOASTS_ENABLED / NOC_GLOBAL_SETTING_ALLOW_CRITICAL_TOASTS_ABOVE_LOCK)")
        .source_hint("Windows Notifications Settings 注册表读写与回读")
        .note("Managed：直接读写 Windows 通知全局开关与锁屏关键通知键值并回读校验，实现应用内勿扰模式切换。")
        .build(),

        ItemBuilder::new(
            "system.focus_session_duration",
            "专注时段",
            "Focus sessions",
            "应用内设置专注时长（15–90 分钟或自定义）并一键开始/倒计时/结束专注（自动开启与恢复勿扰）",
            System, "专注", "Focus",
        )
        .pinyin("zhuanzhu shiduan shichang", "zzsd")
        .aliases(&["专注时段", "番茄钟", "focus session"])
        .tags(&["focus"])
        .uri("ms-settings:focusassist")
        .status(Managed).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::Action { action_label: "开始专注".to_string() }, SettingValue::String("refresh".to_string()))
        .hint(r"HKCU\Software\Rudderset\FocusSession + Notifications\Settings DND auto-toggle")
        .note("Managed：应用内专注计时器与时长配置；开始专注时自动启用勿扰模式，结束后自动恢复原通知状态。")
        .build(),

        ItemBuilder::new(
            "system.display_brightness_adaptive",
            "根据照明更改亮度",
            "Change brightness when lighting changes",
            "传感器自适应亮度：根据环境光自动调整屏幕亮度",
            System, "显示", "Display",
        )
        .pinyin("zishiying liangdu zhaoming", "zsyd")
        .aliases(&["自适应亮度", "自动亮度", "根据照明更改亮度", "adaptive brightness", "sensor brightness"])
        .tags(&["display", "battery"])
        .uri("ms-settings:display")
        .status(Native).risk(Low).perm(Admin).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\AdaptiveBrightness\Enabled")
        .note(r"Native：传感器/环境光自适应亮度（AdaptiveBrightness\Enabled）。不是「根据内容更改亮度」(CABC)。")
        .source_hint("HKLM AdaptiveBrightness")
        .build(),

        ItemBuilder::new(
            "system.display_brightness_content",
            "根据内容更改亮度",
            "Change brightness based on content",
            "内容自适应亮度（CABC）依赖 OEM/显示驱动；应用内只读探测，不把传感器自适应开关冒充此项",
            System, "显示", "Display",
        )
        .pinyin("genju neirong genggai liangdu cabc", "gjnr")
        .aliases(&["根据内容更改亮度", "内容自适应亮度", "CABC", "content adaptive brightness"])
        .tags(&["display", "battery", "oem"])
        .uri("ms-settings:display")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("cabc_probe".into()))
        .hint(r"Display adapter FeatureTestControl probe; OEM content CABC (separate from sensor AdaptiveBrightness)")
        .note("ReadOnly：内容 CABC 无通用可验证写入路径。传感器自适应亮度见 system.display_brightness_adaptive。")
        .source_hint("显示驱动探测")
        .build(),

        ItemBuilder::new(
            "system.multiple_displays",
            "多显示器投影模式",
            "Multiple displays projection",
            "仅电脑屏幕 / 复制 / 扩展 / 第二屏幕（应用内直接调用 Win32 QueryDisplayConfig / SetDisplayConfig）",
            System, "显示", "Display",
        )
        .pinyin("duo xianshiqi touying", "dxsq")
        .aliases(&["投影", "扩展屏幕", "复制屏幕", "第二屏幕", "Win+P", "SetDisplayConfig"])
        .tags(&["display", "multi-monitor", "quick"])
        .uri("ms-settings:display")
        .status(Managed).risk(Medium).perm(User)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("internal", "仅电脑屏幕", "PC screen only"),
                    opt("clone", "复制", "Duplicate"),
                    opt("extend", "扩展", "Extend"),
                    opt("external", "仅第二屏幕", "Second screen only"),
                ],
            },
            SettingValue::String("extend".to_string()),
        )
        .hint("user32.dll QueryDisplayConfig(QDC_DATABASE_CURRENT) + SetDisplayConfig(SDC_APPLY | SDC_TOPOLOGY_*)")
        .note("Managed：直接调用 Win32 QueryDisplayConfig 读取真实投影拓扑，并通过 SetDisplayConfig 切换，无需拉起外部 DisplaySwitch.exe。")
        .build(),

        ItemBuilder::new(
            "system.activation",
            "激活状态与 Windows 版本",
            "Activation & edition",
            "只读显示当前 Windows 版本与激活相关注册表信息",
            System, "激活", "Activation",
        )
        .pinyin("jihuo zhuangtai", "jh")
        .aliases(&["激活", "正版", "产品密钥", "activation", "edition"])
        .tags(&["system", "about"])
        .uri("ms-settings:activation")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::None)
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion ProductName/EditionID/DisplayVersion")
        .note("更改产品密钥与激活向导仍走系统激活页；此处只读")
        .build(),

        ItemBuilder::new(
            "system.troubleshoot",
            "疑难解答",
            "Troubleshoot",
            "应用内运行网络、音频、Windows 更新、蓝牙与打印后台处理诊断及一键修复",
            System, "疑难解答", "Troubleshoot",
        )
        .pinyin("yinan jieda", "ynjd")
        .aliases(&["疑难解答", "故障排除", "troubleshoot", "诊断"])
        .tags(&["support"])
        .uri("ms-settings:troubleshoot")
        .status(Managed).risk(Medium).perm(User)
        .control(SettingControl::Action { action_label: "运行诊断".to_string() }, SettingValue::String("idle".to_string()))
        .hint("In-app diagnostics & repair: Network, Audio (Audiosrv), Windows Update (wuauserv/bits/cryptsvc), Bluetooth (bthserv), Print Spooler")
        .note("Managed：完全在应用内执行服务检查、连通性检测与常见修复并展示逐项诊断结果，不再调用已弃用的外部 msdt.exe。")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_11(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "system.recovery_advanced_startup",
            "高级启动（重启到 WinRE）",
            "Advanced startup",
            "重启进入 Windows 恢复环境（固件、安全模式、启动设置）",
            System, "恢复", "Recovery",
        )
        .pinyin("gaoji qidong huifu", "gjqd")
        .aliases(&["高级启动", "WinRE", "恢复环境", "安全模式入口"])
        .tags(&["recovery"])
        .uri("ms-settings:recovery")
        .status(Managed).risk(Critical).perm(Admin).recoverable(false).advanced()
        .control(SettingControl::Action { action_label: "安排高级启动重启".to_string() }, SettingValue::String("idle".to_string()))
        .hint("shutdown /r /o /t 120")
        .note("高危：会安排重启；安全工作流需确认；开发环境默认不自动执行")
        .build(),

        ItemBuilder::new(
            "system.recovery_reset",
            "重置此电脑",
            "Reset this PC",
            "系统硬锁：重置此电脑涉及受保护的 Windows 恢复环境（WinRE），仅能由系统自身向导执行",
            System, "恢复", "Recovery",
        )
        .pinyin("zhongzhi diannao", "zzdn")
        .aliases(&["重置此电脑", "恢复出厂", "reset pc"])
        .tags(&["recovery"])
        .uri("ms-settings:recovery")
        .status(Managed).risk(Critical).perm(Admin).recoverable(false)
        .control(SettingControl::Action { action_label: "打开系统重置向导".to_string() }, SettingValue::String("idle".into()))
        .hint("OS-locked: requires Windows Recovery Environment (WinRE) via ms-settings:recovery")
        .note("系统硬锁说明：重装与出厂重置依赖受系统保护的 WinRE 恢复环境，第三方软件无法替代执行；此处仅在二次确认后打开系统恢复向导。")
        .source_hint("系统恢复页（WinRE 硬锁）")
        .build(),

        ItemBuilder::new(
            "system.phone_link",
            "Phone Link 包探测（只读）",
            "Mobile devices / Phone Link",
            "只读探测 Phone Link / Your Phone 包是否存在；配对与同步仍用系统页",
            BluetoothAndDevices, "移动设备", "Mobile devices",
        )
        .pinyin("shouji lianjie", "sjlj")
        .aliases(&["手机连接", "Your Phone", "Phone Link", "安卓联动"])
        .tags(&["phone"])
        .uri("ms-settings:mobile-devices")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("phone_link".into()))
        .hint("Appx PhoneExperienceHost/YourPhone presence; pairing via system page")
        .note("ReadOnly：只读探测；配对/链接保留系统页")
        .build(),

        // Personalization: Fonts + lock screen extras
        ItemBuilder::new(
            "personalization.fonts_cleartype",
            "ClearType 文本平滑",
            "ClearType text",
            "开启 ClearType 字体平滑以改善 LCD 文本清晰度",
            Personalization, "字体", "Fonts",
        )
        .pinyin("cleartype ziti pinghua", "ct")
        .aliases(&["ClearType", "字体平滑", "文字清晰"])
        .tags(&["fonts", "display"])
        .uri("ms-settings:fonts")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Control Panel\Desktop FontSmoothingType=2 / FontSmoothing=2")
        .build(),

        ItemBuilder::new(
            "personalization.fonts_folder",
            "打开字体文件夹",
            "Open Fonts folder",
            "后备：打开系统 Fonts 目录以安装或卸载字体（应用内列表见「已安装字体」）",
            Personalization, "字体", "Fonts",
        )
        .pinyin("ziti wenjianjia", "zt")
        .aliases(&["字体", "安装字体", "fonts"])
        .tags(&["fonts"])
        .uri("ms-settings:fonts")
        .status(Managed).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::Action { action_label: "打开 Fonts 文件夹（后备）".to_string() }, SettingValue::String("idle".to_string()))
        .hint(r"explorer shell:Fonts")
        .note("Managed 后备动作：仅打开文件夹。字体名称列表见 personalization.fonts_installed。")
        .build(),

        ItemBuilder::new(
            "personalization.fonts_installed",
            "已安装字体与字体管理",
            "Installed fonts & manager",
            "应用内搜索、实时预览已安装字体名称与路径，支持安装用户字体（HKCU）与卸载用户字体",
            Personalization, "字体", "Fonts",
        )
        .pinyin("yianzhuang ziti", "yazt")
        .aliases(&["已安装字体", "字体列表", "installed fonts", "字体数量", "字体管理"])
        .tags(&["fonts", "personalization"])
        .uri("ms-settings:fonts")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Text { placeholder: "refresh | install:<path> | confirm_uninstall:<name> | open（后备）".into() }, SettingValue::String("refresh".into()))
        .hint(r"HKLM/HKCU\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts + %LOCALAPPDATA%\Microsoft\Windows\Fonts + AddFontResourceW")
        .note("Managed：应用内列举系统与用户字体名称并实时渲染示例文本；支持用户级安装与二次确认卸载用户字体（拒绝删除系统字体）；打开 Fonts 文件夹仅作为辅助后备。")
        .source_hint("HKLM/HKCU Fonts 注册表 + 用户字体目录")
        .build(),

        ItemBuilder::new(
            "personalization.lockscreen_funfacts",
            "锁屏状态趣味事实、提示和技巧",
            "Lock screen fun facts",
            "在锁屏界面显示 Windows 聚焦趣味事实与提示",
            Personalization, "锁屏界面", "Lock screen",
        )
        .pinyin("suoping quweishishi", "spqw")
        .aliases(&["锁屏提示", "趣味事实", "Windows 聚焦", "fun facts"])
        .tags(&["lockscreen"])
        .uri("ms-settings:lockscreen")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager RotatingLockScreenOverlayEnabled / SubscribedContent-338387Enabled")
        .build(),

        ItemBuilder::new(
            "personalization.device_usage",
            "设备使用方式建议",
            "Device usage",
            "关闭基于设备使用方式的建议内容（减少推销）",
            Personalization, "设备使用情况", "Device usage",
        )
        .pinyin("shebei shiyong fangshi", "sbsy")
        .aliases(&["设备使用情况", "使用方式", "device usage"])
        .tags(&["no-ads", "privacy"])
        .uri("ms-settings:deviceusage")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\CloudStore device usage / ContentDeliveryManager")
        .note("建议 #64：设置内不要放广告和订阅推荐")
        .build(),

        ItemBuilder::new(
            "personalization.touch_keyboard_auto",
            "触摸键盘在桌面模式自动显示",
            "Touch keyboard auto-invoke on desktop",
            "在桌面模式下点击文本框时是否自动显示触摸键盘（对应个性化 → 触摸键盘）",
            TimeAndLanguage, "输入", "Typing",
        )
        .pinyin("chumo jianpan zidong xianshi", "cmjp")
        .aliases(&["触摸键盘", "软键盘", "TabTip", "touch keyboard", "屏幕键盘自动弹出"])
        .tags(&["input", "keyboard", "tablet"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\TabletTip\1.7\EnableDesktopModeAutoInvocation")
        .note("Native：写入并回读 EnableDesktopModeAutoInvocation；TabTip 进程可能需重启后完全生效")
        .source_hint("HKCU TabletTip\\1.7")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_touch_keyboard_icon",
            "任务栏触控键盘图标",
            "Touch keyboard icon on taskbar",
            "任务栏系统托盘是否显示触控键盘图标（TipbandDesiredVisibility：从不/始终/无物理键盘时）",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan chumo jianpan tubiao", "rwlcm")
        .aliases(&["触控键盘图标", "TipbandDesiredVisibility", "touch keyboard icon", "触摸键盘图标"])
        .tags(&["taskbar", "keyboard", "tablet"])
        .uri("ms-settings:taskbar")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("never", "从不", "Never"),
                    opt("always", "始终", "Always"),
                    opt("no_keyboard", "没有键盘时", "When no keyboard attached"),
                ],
            },
            SettingValue::String("always".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\TabletTip\1.7\TipbandDesiredVisibility")
        .note("Native：写入 TipbandDesiredVisibility（0/1/2）并回读。与 personalization.touch_keyboard_auto（桌面自动弹出）不同。可能需重启资源管理器。")
        .source_hint(r"TabletTip\1.7\TipbandDesiredVisibility")
        .build(),

        ItemBuilder::new(
            "accounts.other_users",
            "其他用户（本机账户列表）",
            "Other users",
            "应用内列出本机本地用户，并可启用/禁用本地账户（禁止禁用当前用户）；创建/删除微软账户仍走系统向导",
            Accounts, "其他用户", "Other users",
        )
        .pinyin("qita yonghu", "qtyh")
        .aliases(&["其他用户", "本地用户", "家庭以外的用户", "other users"])
        .tags(&["accounts"])
        .uri("ms-settings:otherusers")
        .status(Managed).risk(High).perm(Admin)
        .control(SettingControl::Action { action_label: "刷新本机用户".into() }, SettingValue::String("refresh".into()))
        .hint("NetUserEnum / net user")
        .note("Managed：枚举 + 启用/禁用本地账户；创建微软账户/家庭儿童账户仍走系统向导")
        .build(),

        ItemBuilder::new(
            "accounts.email_accounts",
            "电子邮件和账户",
            "Email & accounts",
            "只读探测本机已登录的微软账户/邮箱相关身份；添加或移除仍打开系统页",
            Accounts, "电子邮件和账户", "Email & accounts",
        )
        .pinyin("dianzi youjian zhanghu", "dzyj")
        .aliases(&["邮箱账户", "email accounts", "电子邮件和账户"])
        .uri("ms-settings:emailandaccounts")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("email_accounts: probing".into()))
        .hint(r"Whoami / Windows identity + IdentityCRL clues; add/remove via system page")
        .note("ReadOnly：不在应用内伪造邮箱账户写入")
        .source_hint("本机账户身份探测")
        .build(),

        // Time & language: Typing extras + Speech
        ItemBuilder::new(
            "time.typing_autocorrect",
            "输入时自动更正拼写的词",
            "Autocorrect misspelled words",
            "硬件键盘输入自动更正",
            TimeAndLanguage, "输入", "Typing",
        )
        .pinyin("zidong gengzheng", "zdgz")
        .aliases(&["自动更正", "拼写更正", "autocorrect"])
        .tags(&["typing"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\TabletTip\1.7 EnableAutocorrection")
        .build(),

        ItemBuilder::new(
            "time.typing_highlight",
            "突出显示拼写错误的词",
            "Highlight misspelled words",
            "在输入时标记拼写错误",
            TimeAndLanguage, "输入", "Typing",
        )
        .pinyin("tuchu pinxie cuowu", "tcpx")
        .aliases(&["拼写检查", "红色波浪线", "spell check"])
        .tags(&["typing"])
        .uri("ms-settings:typing")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\TabletTip\1.7 EnableSpellchecking")
        .build(),

        ItemBuilder::new(
            "time.speech_online",
            "在线语音识别",
            "Online speech recognition",
            "允许使用基于云的语音识别服务",
            TimeAndLanguage, "语音", "Speech",
        )
        .pinyin("zaixian yuyin shibie", "zx yy")
        .aliases(&["语音识别", "在线语音", "speech recognition"])
        .tags(&["speech", "privacy"])
        .uri("ms-settings:speech")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy HasAccepted")
        .policy_may_lock()
        .build(),

        // Accessibility: Hearing, Captions, Keyboard, Mouse, Eye control
        ItemBuilder::new(
            "accessibility.mono_audio",
            "单声道音频",
            "Mono audio",
            "将左右声道合并为单声道",
            Accessibility, "听力", "Hearing",
        )
        .pinyin("danshengdao yinpin", "dsd")
        .aliases(&["单声道", "mono audio"])
        .tags(&["accessibility", "audio"])
        .uri("ms-settings:easeofaccess-audio")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Multimedia\Audio AccessibilityMonoMixState")
        .build(),

        ItemBuilder::new(
            "accessibility.audio_description",
            "音频描述",
            "Audio description",
            "为视频开启音频描述（SPI_GET/SETAUDIODESCRIPTION）",
            Accessibility, "听力", "Hearing",
        )
        .pinyin("yinpin miaoshu", "ypms")
        .aliases(&["音频描述", "AudioDescription", "audio description"])
        .tags(&["accessibility", "audio"])
        .uri("ms-settings:easeofaccess-audio")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SPI_GETAUDIODESCRIPTION / SPI_SETAUDIODESCRIPTION (AUDIODESCRIPTION.Enabled)")
        .note("Native：SystemParametersInfoW 读写 AUDIODESCRIPTION.Enabled 并回读；保留原 Locale。")
        .source_hint("SPI AUDIODESCRIPTION")
        .build(),

        ItemBuilder::new(
            "accessibility.visual_alerts",
            "音频的视觉通知",
            "Visual notifications for sound",
            "在听到声音时闪烁屏幕或活动窗口的标题栏（Sound Sentry）",
            Accessibility, "听力", "Hearing",
        )
        .pinyin("yupin shijue tongzhi", "yp sj")
        .aliases(&["声音视觉通知", "闪烁窗口", "Sound Sentry", "ShowSounds"])
        .tags(&["accessibility"])
        .uri("ms-settings:easeofaccess-audio")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("off", "关闭", "Off"),
                    opt("titlebar", "闪烁活动窗口标题栏", "Flash active title bar"),
                    opt("window", "闪烁活动窗口", "Flash active window"),
                    opt("display", "闪烁整个显示屏", "Flash entire display"),
                ],
            },
            SettingValue::String("off".to_string()),
        )
        .hint(r"HKCU\Control Panel\Accessibility\SoundSentry Flags + WindowsEffect")
        .note("Native：写入 SoundSentry Flags（REG_SZ 3/2）与 WindowsEffect（0/1/2/3）并回读。不再误用 MessageDuration（通知停留秒数，见 system.notification_duration）。")
        .source_hint(r"SoundSentry\WindowsEffect")
        .build(),

        ItemBuilder::new(
            "system.notification_duration",
            "通知显示时长",
            "Show notifications for",
            "通知横幅在屏幕上停留的秒数（Accessibility\\MessageDuration；低于 5 仍按 5 秒）",
            System, "通知", "Notifications",
        )
        .pinyin("tongzhi xianshi shichang", "tzxs")
        .aliases(&["通知停留时间", "notification duration", "MessageDuration", "显示通知的时间"])
        .tags(&["notifications", "accessibility"])
        .uri("ms-settings:easeofaccess-visualeffects")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("5", "5 秒", "5 seconds"),
                    opt("7", "7 秒", "7 seconds"),
                    opt("15", "15 秒", "15 seconds"),
                    opt("30", "30 秒", "30 seconds"),
                    opt("60", "1 分钟", "1 minute"),
                    opt("300", "5 分钟", "5 minutes"),
                ],
            },
            SettingValue::String("5".to_string()),
        )
        .hint(r"HKCU\Control Panel\Accessibility\MessageDuration")
        .note("Native：写入 MessageDuration（秒）并回读。设置 UI 通常在辅助功能 › 视觉效果「显示通知的时间」。")
        .source_hint(r"Accessibility\MessageDuration")
        .build(),

        ItemBuilder::new(
            "accessibility.captions",
            "辅助功能 CaptionsOn",
            "Accessibility CaptionsOn",
            "读写 Accessibility\\CaptionsOn（未证实为 Win11「实时字幕」总开关；勿与 LiveCaptions 混淆）",
            Accessibility, "字幕", "Captions",
        )
        .pinyin("fuzhu gongneng CaptionsOn", "fzg")
        .aliases(&["CaptionsOn", "辅助功能字幕", "accessibility captions"])
        .tags(&["accessibility", "captions"])
        .uri("ms-settings:easeofaccess-closedcaptioning")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Accessibility\CaptionsOn")
        .note("Native：写入 CaptionsOn 并回读。公开教程未将其列为 Live Captions 总开关；实时字幕音频/脏话过滤见 LiveCaptions\\UI，样式见 caption_style。")
        .source_hint(r"Accessibility\CaptionsOn")
        .build(),

        ItemBuilder::new(
            "accessibility.live_captions_audio",
            "实时字幕音频源",
            "Live captions audio source",
            "选择实时字幕捕获系统音频、麦克风、两者或关闭",
            Accessibility, "字幕", "Captions",
        )
        .pinyin("shishi zimu yinpin yuan", "sszm")
        .aliases(&["实时字幕音频", "AudioCaptureMode", "live captions audio", "包含系统音频"])
        .tags(&["accessibility", "captions"])
        .uri("ms-settings:easeofaccess-livecaptions")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("none", "无", "None"),
                opt("system", "仅系统音频", "System audio only"),
                opt("microphone", "仅麦克风", "Microphone only"),
                opt("both", "系统音频和麦克风", "System and microphone"),
            ],
        }, SettingValue::String("system".into()))
        .hint(r"HKCU\Software\Microsoft\LiveCaptions\UI\AudioCaptureMode")
        .note("Native：写入 AudioCaptureMode（0/1/2/3）并回读。CaptionsOn 未证实为实时字幕总开关；本项只控制音频源。")
        .source_hint("LiveCaptions UI AudioCaptureMode")
        .build(),

        ItemBuilder::new(
            "accessibility.live_captions_profanity_filter",
            "实时字幕脏话过滤",
            "Live captions profanity filter",
            "实时字幕是否用星号过滤不雅用语（LiveCaptions UI ProfanityFilterOn）",
            Accessibility, "字幕", "Captions",
        )
        .pinyin("shishi zimu zanghua guolv", "sszm")
        .aliases(&["脏话过滤", "ProfanityFilterOn", "profanity filter", "过滤不雅用语"])
        .tags(&["accessibility", "captions"])
        .uri("ms-settings:easeofaccess-livecaptions")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\LiveCaptions\UI\ProfanityFilterOn")
        .note("Native：写入 ProfanityFilterOn 并回读。可能需重启 LiveCaptions.exe 后界面完全生效。")
        .source_hint(r"LiveCaptions UI ProfanityFilterOn")
        .build(),

        ItemBuilder::new(
            "accessibility.caption_style",
            "字幕样式",
            "Caption style",
            "选择封闭式/实时字幕预定义样式（ClosedCaptioning CurrentSelectedTheme CLSID）",
            Accessibility, "字幕", "Captions",
        )
        .pinyin("zimu yangshi", "zmys")
        .aliases(&["字幕样式", "CurrentSelectedTheme", "caption style", "字幕外观"])
        .tags(&["accessibility", "captions"])
        .uri("ms-settings:easeofaccess-closedcaptioning")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("default", "默认", "Default"),
                opt("white_on_black", "白字黑底", "White on black"),
                opt("large", "大文本", "Large text"),
                opt("yellow_on_blue", "黄字蓝底", "Yellow on blue"),
                opt("small_caps", "小型大写字母", "Small caps"),
            ],
        }, SettingValue::String("default".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\ClosedCaptioning\CurrentSelectedTheme")
        .note("Native：写入预定义主题 CLSID 并回读。自定义主题不在本选择器。")
        .source_hint(r"ClosedCaptioning\CurrentSelectedTheme")
        .build(),


        ItemBuilder::new(
            "accessibility.sticky_keys",
            "粘滞键",
            "Sticky keys",
            "允许一次按一个修饰键（Shift/Ctrl/Alt）完成组合键",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("nianzhi jian", "nzj")
        .aliases(&["粘滞键", "sticky keys"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SPI_SETSTICKYKEYS + HKCU\Control Panel\Accessibility\StickyKeys Flags")
        .build(),

        ItemBuilder::new(
            "accessibility.filter_keys",
            "筛选键",
            "Filter keys",
            "忽略短暂或重复的按键",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("shaixuan jian", "sxj")
        .aliases(&["筛选键", "filter keys"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SPI_SETFILTERKEYS + HKCU\Control Panel\Accessibility\Keyboard Response Flags")
        .build(),


    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_12(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "accessibility.filter_keys_hotkey",
            "筛选键快捷键",
            "Filter keys shortcut",
            "按住右 Shift 八秒可开关筛选键",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("shaixuanjian kuaijiejian", "sxjkj")
        .aliases(&["筛选键热键", "FKF_HOTKEYACTIVE", "filter keys hotkey", "右 Shift 筛选键"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SPI_SETFILTERKEYS FKF_HOTKEYACTIVE")
        .note("Native：SystemParametersInfoW 读写 FKF_HOTKEYACTIVE 并回读。")
        .source_hint("SPI FILTERKEYS flags")
        .build(),

        ItemBuilder::new(
            "accessibility.filter_keys_sound",
            "筛选键按键时发出声音",
            "Beep when keys are pressed (filter keys)",
            "筛选键接受按键时播放咔嗒声",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("shaixuanjian shengyin", "sxjsy")
        .aliases(&["筛选键提示音", "FKF_CLICKON", "filter keys beep"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SPI_SETFILTERKEYS FKF_CLICKON")
        .note("Native：SystemParametersInfoW 读写 FKF_CLICKON 并回读。")
        .source_hint("SPI FILTERKEYS flags")
        .build(),

        ItemBuilder::new(
            "accessibility.filter_keys_mode",
            "筛选键模式",
            "Filter keys mode",
            "慢速键（需按住才接受）或弹起键（忽略快速重复按键）",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("shaixuanjian moshi", "sxjms")
        .aliases(&["慢速键", "弹起键", "bounce keys", "slow keys", "filter keys mode"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("slow", "慢速键", "Slow keys"),
                opt("bounce", "弹起键", "Bounce keys"),
            ],
        }, SettingValue::String("slow".into()))
        .hint(r"SPI FILTERKEYS WaitMSec vs BounceMSec")
        .note("Native：BounceMSec>0 为弹起键，否则为慢速键；写入后回读模式。")
        .source_hint("SPI FILTERKEYS timings")
        .build(),

        ItemBuilder::new(
            "accessibility.filter_keys_time_ms",
            "筛选键接受时间",
            "Filter keys acceptance time",
            "慢速键等待时间或弹起键忽略间隔（毫秒）",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("shaixuanjian shijian", "sxjsj")
        .aliases(&["筛选键延迟", "bounce time", "wait time", "filter keys ms"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 100, max: 2000, step: 100, unit: "ms".into() }, SettingValue::Int(1000))
        .hint(r"SPI FILTERKEYS iWaitMSec / iBounceMSec")
        .note("Native：按当前模式写入 Wait 或 Bounce 毫秒并回读。")
        .source_hint("SPI FILTERKEYS timings")
        .build(),

        ItemBuilder::new(
            "accessibility.sticky_keys_hotkey",
            "粘滞键快捷键",
            "Sticky keys shortcut",
            "按 Shift 五次可开关粘滞键",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("nianzhijian kuaijiejian", "nzjkj")
        .aliases(&["粘滞键热键", "SKF_HOTKEYACTIVE", "sticky keys hotkey"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"SPI_SETSTICKYKEYS SKF_HOTKEYACTIVE")
        .note("Native：SystemParametersInfoW 读写 SKF_HOTKEYACTIVE 并回读。")
        .source_hint("SPI STICKYKEYS flags")
        .build(),

        ItemBuilder::new(
            "accessibility.sticky_keys_sound",
            "粘滞键打开时播放声音",
            "Play a sound when sticky keys are turned on or off",
            "修改修饰键状态时播放声音反馈",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("nianzhijian shengyin", "nzjsy")
        .aliases(&["粘滞键声音", "SKF_AUDIBLEFEEDBACK", "sticky keys sound"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"SPI_SETSTICKYKEYS SKF_AUDIBLEFEEDBACK")
        .note("Native：SystemParametersInfoW 读写 SKF_AUDIBLEFEEDBACK 并回读。")
        .source_hint("SPI STICKYKEYS flags")
        .build(),

        ItemBuilder::new(
            "accessibility.toggle_keys_hotkey",
            "切换键快捷键",
            "Toggle keys shortcut",
            "按住 Num Lock 五秒可开关切换键",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("qiehuanjian kuaijiejian", "qhjkj")
        .aliases(&["切换键热键", "TKF_HOTKEYACTIVE", "toggle keys hotkey"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SPI_SETTOGGLEKEYS TKF_HOTKEYACTIVE")
        .note("Native：SystemParametersInfoW 读写 TKF_HOTKEYACTIVE 并回读。")
        .source_hint("SPI TOGGLEKEYS flags")
        .build(),

        ItemBuilder::new(
            "accessibility.mouse_keys_max_speed",
            "鼠标键最大速度",
            "Mouse keys maximum speed",
            "用数字键盘移动指针时的最大速度",
            Accessibility, "鼠标", "Mouse",
        )
        .pinyin("shubiaojian zuida sudu", "sbjsd")
        .aliases(&["鼠标键速度", "iMaxSpeed", "mouse keys speed"])
        .tags(&["accessibility", "mouse"])
        .uri("ms-settings:easeofaccess-mouse")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 10, max: 100, step: 5, unit: "".into() }, SettingValue::Int(40))
        .hint(r"SPI_SETMOUSEKEYS iMaxSpeed")
        .note("Native：SystemParametersInfoW 读写 iMaxSpeed 并回读。")
        .source_hint("SPI MOUSEKEYS")
        .build(),

        ItemBuilder::new(
            "accessibility.mouse_keys_accel",
            "鼠标键加速时间",
            "Mouse keys acceleration time",
            "指针加速到最大速度所需时间（毫秒）",
            Accessibility, "鼠标", "Mouse",
        )
        .pinyin("shubiaojian jiasu shijian", "sbjjs")
        .aliases(&["鼠标键加速", "iTimeToMaxSpeed", "mouse keys acceleration"])
        .tags(&["accessibility", "mouse"])
        .uri("ms-settings:easeofaccess-mouse")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 500, max: 5000, step: 100, unit: "ms".into() }, SettingValue::Int(3000))
        .hint(r"SPI_SETMOUSEKEYS iTimeToMaxSpeed")
        .note("Native：SystemParametersInfoW 读写 iTimeToMaxSpeed 并回读。")
        .source_hint("SPI MOUSEKEYS")
        .build(),

        ItemBuilder::new(
            "devices.mouse_pointer_scheme",
            "鼠标指针方案",
            "Mouse pointer scheme",
            "选择系统鼠标指针方案（Windows 默认 / 黑 / 反色等）。自定义方案显示为「当前自定义」。",
            BluetoothAndDevices, "鼠标", "Mouse",
        )
        .pinyin("shubiao zhizhen fangan", "sbzf")
        .aliases(&["指针方案", "鼠标方案", "cursor scheme", "Windows Black", "Windows Inverted", "指针样式"])
        .tags(&["mouse", "pointer"])
        .uri("ms-settings:easeofaccess-mousepointer")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("windows_default", "Windows 默认", "Windows Default"),
                opt("windows_black", "Windows 黑色", "Windows Black"),
                opt("windows_inverted", "Windows 反色", "Windows Inverted"),
                opt("windows_large", "Windows 大号", "Windows large / magnified"),
                opt("custom", "当前自定义（只读保留）", "Current custom (keep)"),
            ],
        }, SettingValue::String("windows_default".into()))
        .hint(r"HKCU\Control Panel\Cursors + Schemes + SPI_SETCURSORS")
        .note("Native：从 HKLM/HKCU Schemes 加载方案写入 Cursors 各指针并 SPI_SETCURSORS，回读默认方案名。选 custom 不改动。指针颜色（Win11 彩色指针）本轮仍跳过。")
        .source_hint("Control Panel\\Cursors")
        .build(),


        ItemBuilder::new(
            "accessibility.toggle_keys",
            "切换键",
            "Toggle keys",
            "按下 Caps/Num/Scroll Lock 时播放提示音",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("qiehuan jian", "qhj")
        .aliases(&["切换键", "toggle keys"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SPI_SETTOGGLEKEYS + HKCU\Control Panel\Accessibility\ToggleKeys Flags")
        .build(),

        ItemBuilder::new(
            "accessibility.underline_shortcuts",
            "访问键下划线",
            "Underline access keys",
            "始终显示菜单与控件访问键的下划线（无需按 Alt）",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("fangwenjian xiahuaxian", "fwjxhx")
        .aliases(&["下划线快捷键", "访问键", "KeyboardCues", "underline shortcuts", "access keys"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"SPI_GET/SETKEYBOARDCUES (0x100A/0x100B)")
        .note("Native：SystemParametersInfoW KEYBOARDCUES 读写并回读。对应辅助功能 > 键盘。")
        .source_hint("SPI_KEYBOARDCUES")
        .build(),


        ItemBuilder::new(
            "accessibility.mouse_keys",
            "鼠标键",
            "Mouse keys",
            "用数字小键盘移动鼠标指针",
            Accessibility, "鼠标", "Mouse",
        )
        .pinyin("shubiao jian", "sbj")
        .aliases(&["鼠标键", "mouse keys", "小键盘鼠标"])
        .tags(&["accessibility", "mouse"])
        .uri("ms-settings:easeofaccess-mouse")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Control Panel\Accessibility\MouseKeys Flags")
        .build(),

        ItemBuilder::new(
            "accessibility.text_cursor_indicator",
            "文本光标指示器",
            "Text cursor indicator",
            "显示彩色指示器以便更容易找到文本光标",
            Accessibility, "文本光标", "Text cursor",
        )
        .pinyin("wenben guangbiao", "wbgb")
        .aliases(&["光标指示器", "文本光标", "caret indicator"])
        .tags(&["accessibility"])
        .uri("ms-settings:easeofaccess-cursor")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Accessibility CursorIndicator_Status")
        .build(),

        ItemBuilder::new(
            "accessibility.text_cursor_indicator_size",
            "文本光标指示器大小",
            "Text cursor indicator size",
            "设置文本光标指示器大小（1–5，默认 5；CursorIndicator\\IndicatorType）",
            Accessibility, "文本光标", "Text cursor",
        )
        .pinyin("wenben guangbiao zhishiqi daxiao", "wbgbdx")
        .aliases(&["光标指示器大小", "IndicatorType", "text cursor indicator size"])
        .tags(&["accessibility", "cursor"])
        .uri("ms-settings:easeofaccess-cursor")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 1, max: 5, step: 1, unit: "级".into() }, SettingValue::Int(5))
        .hint(r"HKCU\Software\Microsoft\Accessibility\CursorIndicator\IndicatorType")
        .note("Native：写入 CursorIndicator\\IndicatorType（1–5）并回读。颜色键 IndicatorColor 因未确认字节序暂不猜写。")
        .source_hint(r"CursorIndicator\IndicatorType")
        .build(),

        ItemBuilder::new(
            "accessibility.text_cursor_thickness",
            "文本光标粗细",
            "Text cursor thickness",
            "调整文本插入点（caret）宽度（1–20 像素，Control Panel\\Desktop\\CaretWidth）",
            Accessibility, "文本光标", "Text cursor",
        )
        .pinyin("wenben guangbiao cuxi", "wbgbcx")
        .aliases(&["光标粗细", "CaretWidth", "插入点宽度", "text cursor width"])
        .tags(&["accessibility", "cursor"])
        .uri("ms-settings:easeofaccess-cursor")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Range { min: 1, max: 20, step: 1, unit: "px".into() }, SettingValue::Int(1))
        .hint(r"HKCU\Control Panel\Desktop\CaretWidth")
        .note("Native：写入 CaretWidth（1–20）并回读。生效常需注销或重启应用。")
        .source_hint(r"Desktop\CaretWidth")
        .build(),

        ItemBuilder::new(
            "accessibility.mouse_pointer_size",
            "鼠标指针大小",
            "Mouse pointer size",
            "放大鼠标指针以便于查看",
            Accessibility, "鼠标指针和触控", "Mouse pointer and touch",
        )
        .pinyin("shubiao zhizhen daxiao", "sbzx")
        .aliases(&["指针大小", "鼠标变大", "pointer size"])
        .tags(&["accessibility", "mouse"])
        .uri("ms-settings:easeofaccess-mousepointer")
        .status(Native).risk(Low).perm(User)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("1", "1（默认）", "1"),
                    opt("2", "2", "2"),
                    opt("3", "3", "3"),
                    opt("4", "4", "4"),
                ],
            },
            SettingValue::String("1".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\Accessibility\CursorSize")
        .note("Native：写入 Accessibility\\CursorSize（1–4）并回读。与 Control Panel\\Cursors\\CursorBaseSize（SPI）不是同一键；本项对齐辅助功能 › 鼠标指针大小。")
        .source_hint(r"Accessibility\CursorSize")
        .build(),

        ItemBuilder::new(
            "accessibility.eye_control",
            "眼球控制",
            "Eye control",
            "探测眼球控制组件；确认后可启动 EyeControl（硬件校准仍走系统页）",
            Accessibility, "眼球控制", "Eye control",
        )
        .pinyin("yanqiu kongzhi", "yqkz")
        .aliases(&["眼球控制", "眼动", "eye control", "gaze"])
        .tags(&["accessibility"])
        .uri("ms-settings:easeofaccess-eyecontrol")
        .status(Managed).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::Action { action_label: "启动眼球控制".to_string() }, SettingValue::String("refresh".into()))
        .hint("EyeControl.exe / Appx EyeControl presence; start launches local binary when found")
        .note("Managed：refresh 只读探测；start 仅在本机找到 EyeControl 时启动。硬件向导不在应用内伪造。")
        .build(),

        // Privacy: more app permission master switches
        ItemBuilder::new(
            "privacy.contacts",
            "联系人",
            "Contacts",
            "应用能否访问联系人",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("lianxiren", "lxr")
        .aliases(&["联系人权限", "contacts"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-contacts")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\contacts")
        .build(),

        ItemBuilder::new(
            "privacy.calendar",
            "日历",
            "Calendar",
            "应用能否访问日历",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("rili", "rl")
        .aliases(&["日历权限", "calendar"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-calendar")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\appointments")
        .build(),

        ItemBuilder::new(
            "privacy.call_history",
            "通话记录",
            "Call history",
            "应用能否访问通话记录",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("tonghua jilu", "thjl")
        .aliases(&["通话记录", "call history"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-callhistory")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\phoneCallHistory")
        .build(),

        ItemBuilder::new(
            "privacy.email",
            "电子邮件",
            "Email",
            "应用能否访问电子邮件",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("dianzi youjian", "dzyj")
        .aliases(&["邮件权限", "email privacy"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-email")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\email")
        .build(),

        ItemBuilder::new(
            "privacy.tasks",
            "任务",
            "Tasks",
            "应用能否访问任务",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("renwu quanxian", "rw")
        .aliases(&["任务权限", "tasks"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-tasks")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\userDataTasks")
        .build(),

        ItemBuilder::new(
            "privacy.messaging",
            "消息",
            "Messaging",
            "应用能否读写消息（短信等）",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("xiaoxi quanxian", "xx")
        .aliases(&["消息权限", "短信", "messaging"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-messaging")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\chat")
        .build(),

        ItemBuilder::new(
            "privacy.radios",
            "无线电",
            "Radios",
            "应用能否控制无线电（如蓝牙）",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("wuxian dian", "wxd")
        .aliases(&["无线电权限", "radios"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-radios")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\radios")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_13(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "privacy.documents",
            "文档库",
            "Documents library",
            "应用能否访问文档库",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("wendang ku", "wdk")
        .aliases(&["文档权限", "documents"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-documents")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\documentsLibrary")
        .build(),

        ItemBuilder::new(
            "privacy.pictures",
            "图片库",
            "Pictures library",
            "应用能否访问图片库",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("tupian ku", "tpk")
        .aliases(&["图片权限", "pictures"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-pictures")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\picturesLibrary")
        .build(),

        ItemBuilder::new(
            "privacy.videos",
            "视频库",
            "Videos library",
            "应用能否访问视频库",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("shipin ku", "spk")
        .aliases(&["视频权限", "videos"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-videos")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\videosLibrary")
        .build(),

        ItemBuilder::new(
            "privacy.file_system",
            "文件系统",
            "File system",
            "应用能否访问文件系统（宽泛访问）",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("wenjian xitong", "wjxt")
        .aliases(&["文件系统权限", "broad file system"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-broadfilesystemaccess")
        .status(Native).risk(High).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\broadFileSystemAccess")
        .build(),

        ItemBuilder::new(
            "privacy.screenshots",
            "屏幕截图与应用",
            "Screenshot and apps",
            "应用能否截取屏幕画面以外的窗口",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("pingmu jietu", "pmjt")
        .aliases(&["截图权限", "screenshots"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-graphicscapturingprogrammatic")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\graphicsCaptureProgrammatic")
        .build(),

        ItemBuilder::new(
            "privacy.account_info",
            "账户信息",
            "Account info",
            "应用能否访问账户名称、头像等账户信息",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("zhanghu xinxi", "zhxx")
        .aliases(&["账户信息权限", "account info"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-accountinfo")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\userAccountInformation")
        .build(),

        ItemBuilder::new(
            "privacy.app_diagnostics",
            "应用诊断",
            "App diagnostics",
            "应用能否获取其他应用的诊断信息",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("yingyong zhenduan", "yyzd")
        .aliases(&["应用诊断", "app diagnostics"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-appdiagnostics")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"ConsentStore\appDiagnostics")
        .build(),

        // Windows Update extras
        ItemBuilder::new(
            "update.optional_updates",
            "可选更新",
            "Optional updates",
            "受控：经 Windows Update Agent COM 列出可选/驱动更新，确认后可安装；系统页仅作后备",
            WindowsUpdate, "其他选项", "More options",
        )
        .pinyin("kexuan gengxin", "kxgx")
        .aliases(&["可选更新", "可选驱动", "optional updates"])
        .tags(&["update"])
        .uri("ms-settings:windowsupdate-optionalupdates")
        .status(Managed).risk(Medium).perm(Admin).recoverable(false)
        .control(SettingControl::Action { action_label: "扫描可选更新".to_string() }, SettingValue::String("idle".into()))
        .hint("UsoClient scan + Microsoft.Update.Session Search/Download/Install for optional/driver updates")
        .note("Managed：WUA COM 真实列出与安装；open 才打开系统可选更新页")
        .source_hint("Windows Update Orchestrator")
        .build(),

        ItemBuilder::new(
            "update.windows_insider",
            "Windows 预览体验计划",
            "Windows Insider Program",
            "只读显示是否配置了 Insider 通道（不在应用内改通道）",
            WindowsUpdate, "Windows 预览体验计划", "Windows Insider Program",
        )
        .pinyin("yulan tiyan insider", "ylty")
        .aliases(&["预览体验", "Insider", "Dev 通道", "Beta"])
        .tags(&["update"])
        .uri("ms-settings:windowsinsider")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::None)
        .hint(r"HKLM\SOFTWARE\Microsoft\WindowsSelfHost\Applicability BranchName / ContentType")
        .note("加入/退出 Insider 需系统向导与重启；此处只读")
        .build(),

        // Devices: Pen & Touch
        ItemBuilder::new(
            "devices.pen_windows_ink",
            "手写笔与 Windows Ink",
            "Pen & Windows Ink",
            "显示视觉效果、手写笔快捷方式等相关偏好",
            BluetoothAndDevices, "笔和 Windows Ink", "Pen & Windows Ink",
        )
        .pinyin("shouxiebi windows ink", "sxbi")
        .aliases(&["手写笔", "Windows Ink", "笔菜单"])
        .tags(&["devices", "pen"])
        .uri("ms-settings:pen")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Pen Workspace PenWorkspaceButtonDesiredVisibility")
        .build(),

        ItemBuilder::new(
            "devices.pen_app_suggestions",
            "笔菜单中的应用建议",
            "Suggested apps in pen menu",
            "在笔菜单中显示推荐应用建议",
            BluetoothAndDevices, "笔和 Windows Ink", "Pen & Windows Ink",
        )
        .pinyin("bi caidan yingyong jianyi", "bcdjy")
        .aliases(&["笔菜单建议", "PenWorkspaceAppSuggestionsEnabled", "ink workspace suggestions"])
        .tags(&["devices", "pen"])
        .uri("ms-settings:pen")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Pen Workspace\PenWorkspaceAppSuggestionsEnabled")
        .note("Native：写入 PenWorkspaceAppSuggestionsEnabled 并回读。笔菜单按钮见 devices.pen_windows_ink。")
        .source_hint("Pen Workspace PenWorkspaceAppSuggestionsEnabled")
        .build(),

        ItemBuilder::new(
            "devices.pen_as_mouse",
            "将笔用作鼠标",
            "Use my pen as a mouse",
            "允许笔在可用时充当鼠标指针（PenInteractionModel）",
            BluetoothAndDevices, "笔和 Windows Ink", "Pen & Windows Ink",
        )
        .pinyin("jiang bi yongzuo shubiao", "jb")
        .aliases(&["笔作鼠标", "PenInteractionModel", "pen as mouse", "将我的笔用作鼠标"])
        .tags(&["pen", "devices"])
        .uri("ms-settings:pen")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\Windows\Pen\PenInteractionModel")
        .note("Native：写入 PenInteractionModel（1=开/0=关）并回读。忽略触摸未收录：公开指南写的 TouchGate 更常被当作触摸屏总开关。")
        .source_hint(r"Windows\Pen\PenInteractionModel")
        .build(),


        ItemBuilder::new(
            "devices.touch_visual_feedback",
            "触摸视觉反馈",
            "Touch visual feedback",
            "触摸屏幕时显示视觉反馈圆点",
            BluetoothAndDevices, "触摸", "Touch",
        )
        .pinyin("chumo shijue fankui", "cm sj")
        .aliases(&["触摸反馈", "touch feedback"])
        .tags(&["devices", "touch"])
        .uri("ms-settings:devices-touch")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Control Panel\Cursors ContactVisualization / GestureVisualization")
        .build(),

        // ======================== HONESTY + IA GAP PASS ========================
        ItemBuilder::new(
            "network.data_usage",
            "数据使用情况",
            "Data usage",
            "应用内只读展示各适配器自开机以来的收发字节（非计费周期）",
            NetworkAndInternet, "数据使用情况", "Data usage",
        )
        .pinyin("shuju shiyong qingkuang", "sjsy")
        .aliases(&["数据用量", "流量", "data usage"])
        .tags(&["network"])
        .uri("ms-settings:datausage")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("data_usage".into()))
        .hint(r"sysinfo Networks + optional limit registry probe")
        .note("ReadOnly：会话累计 + 限制注册表探测；未找到可验证可写的计费周期限额时不提供写入。")
        .build(),

        ItemBuilder::new(
            "network.advanced_sharing",
            "高级共享设置",
            "Advanced sharing settings",
            "应用内开关网络发现、文件/打印机共享、公共文件夹共享与密码保护共享，并回读状态",
            NetworkAndInternet, "高级网络设置", "Advanced network settings",
        )
        .pinyin("gaoji gongxiang shezhi", "gjgx")
        .aliases(&["网络发现", "文件共享", "公共文件夹", "密码保护共享", "advanced sharing", "discovery", "fileshare", "public folder"])
        .tags(&["network"])
        .uri("ms-settings:network-advancedsettings")
        .status(Managed).risk(Medium).perm(Admin)
        .control(SettingControl::Action { action_label: "刷新/开关共享".to_string() }, SettingValue::String("refresh".to_string()))
        .hint(r"Firewall groups + ISharingConfigurationManager DEFSHAREID_PUBLIC + LSA EveryoneIncludesAnonymous/RestrictNullSessAccess")
        .note("Managed：discovery/fileshare/publicfolder/password 均可应用内开关并回读；open 仅为旧界面后备")
        .build(),

        ItemBuilder::new(
            "system.graphics_settings",
            "图形设置",
            "Graphics settings",
            "应用内开关硬件加速 GPU 计划（HwSchMode）；按应用 GPU 偏好仍见系统页",
            System, "显示", "Display",
        )
        .pinyin("tuxing shezhi", "txsz")
        .aliases(&["图形性能", "指定 GPU", "hardware-accelerated GPU scheduling"])
        .tags(&["display", "gpu"])
        .uri("ms-settings:display-advancedgraphics")
        .status(Native).risk(Medium).perm(Admin)
        .control(SettingControl::Select {
            options: vec![
                opt("hw_scheduling_on", "硬件加速 GPU 计划：开", "HW scheduling on"),
                opt("hw_scheduling_off", "硬件加速 GPU 计划：关", "HW scheduling off"),
                opt("default", "默认", "Default"),
            ],
        }, SettingValue::String("hw_scheduling_off".into()))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers\HwSchMode")
        .note("Native：HwSchMode；每应用 GPU 偏好仍用系统图形设置页")
        .build(),

        ItemBuilder::new(
            "system.graphics_auto_hdr",
            "自动 HDR",
            "Auto HDR",
            "为兼容的 DirectX 11/12 游戏自动增强为 HDR（写入 DirectXUserGlobalSettings）",
            System, "显示", "Display",
        )
        .pinyin("zidong hdr auto", "zdhdr")
        .aliases(&["Auto HDR", "自动HDR", "AutoHDREnable"])
        .tags(&["display", "gpu", "hdr", "gaming"])
        .uri("ms-settings:display-advancedgraphics")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences\DirectXUserGlobalSettings AutoHDREnable")
        .note("Native：改 DirectXUserGlobalSettings 中 AutoHDREnable 并回读。需 HDR 显示器才有系统页开关；注册表仍可读写。")
        .source_hint("DirectXUserGlobalSettings AutoHDREnable")
        .build(),

        ItemBuilder::new(
            "system.graphics_windowed_optimizations",
            "窗口化游戏优化",
            "Optimizations for windowed games",
            "为窗口化/无边框游戏启用交换链优化（SwapEffectUpgradeEnable）",
            System, "显示", "Display",
        )
        .pinyin("chuangkouhua youxi youhua", "ckhyx")
        .aliases(&["窗口化优化", "SwapEffectUpgradeEnable", "optimizations for windowed games"])
        .tags(&["display", "gpu", "gaming"])
        .uri("ms-settings:display-advancedgraphics")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences\DirectXUserGlobalSettings SwapEffectUpgradeEnable")
        .note("Native：改 DirectXUserGlobalSettings 中 SwapEffectUpgradeEnable 并回读。游戏需重启后生效。")
        .source_hint("DirectXUserGlobalSettings SwapEffectUpgradeEnable")
        .build(),

        ItemBuilder::new(
            "system.graphics_vrr",
            "可变刷新率",
            "Variable refresh rate",
            "为不原生支持 VRR 的全屏 DirectX 11 游戏启用可变刷新率优化",
            System, "显示", "Display",
        )
        .pinyin("kebian shuaxinlv vrr", "kbshl")
        .aliases(&["VRR", "可变刷新", "VRROptimizeEnable", "FreeSync", "G-SYNC"])
        .tags(&["display", "gpu", "gaming"])
        .uri("ms-settings:display-advancedgraphics")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences\DirectXUserGlobalSettings VRROptimizeEnable")
        .note("Native：改 DirectXUserGlobalSettings 中 VRROptimizeEnable 并回读。需 VRR 显示器与驱动；系统页可能仅在硬件支持时显示。")
        .source_hint("DirectXUserGlobalSettings VRROptimizeEnable")
        .build(),

        ItemBuilder::new(
            "system.notifications_settings",
            "在锁定屏幕上显示通知",
            "Show notifications on the lock screen",
            "锁定时是否显示通知横幅（ALLOW_TOASTS_ABOVE_LOCK；并同步 LockScreenToastEnabled）",
            System, "通知", "Notifications",
        )
        .pinyin("suoding pingmu tongzhi", "sdpm")
        .aliases(&["锁屏通知", "锁定屏幕通知", "ALLOW_TOASTS_ABOVE_LOCK", "lock screen notifications"])
        .tags(&["notifications", "lockscreen"])
        .uri("ms-settings:notifications")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\NOC_GLOBAL_SETTING_ALLOW_TOASTS_ABOVE_LOCK")
        .note("Native：写入 ALLOW_TOASTS_ABOVE_LOCK 并同步 PushNotifications\\LockScreenToastEnabled，再回读 ALLOW_TOASTS_ABOVE_LOCK。提醒/VoIP 见 system.notifications_lock_critical。")
        .source_hint(r"Notifications\Settings\ALLOW_TOASTS_ABOVE_LOCK")
        .build(),

        ItemBuilder::new(
            "privacy.speech",
            "语音服务与语音识别",
            "Speech",
            "控制联机语音识别是否可用",
            PrivacyAndSecurity, "语音", "Speech",
        )
        .pinyin("yuyin shibie", "yysb")
        .aliases(&["语音识别", "speech", "联机语音"])
        .tags(&["privacy", "speech"])
        .uri("ms-settings:privacy-speech")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy HasAccepted")
        .build(),

        ItemBuilder::new(
            "privacy.inking_typing_personalization",
            "墨迹书写和键入个性化",
            "Inking & typing personalization",
            "是否让 Windows 改进墨迹与键入识别",
            PrivacyAndSecurity, "墨迹书写和键入", "Inking & typing",
        )
        .pinyin("moji shuxie jianru gexinghua", "mjsx")
        .aliases(&["输入个性化", "手写个性化", "inking"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-speechtyping")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\InputPersonalization RestrictImplicitInkCollection")
        .build(),

        ItemBuilder::new(
            "privacy.feedback_frequency",
            "反馈频率",
            "Feedback frequency",
            "Windows 征求反馈的频率",
            PrivacyAndSecurity, "诊断和反馈", "Diagnostics & feedback",
        )
        .pinyin("fankui pinlv", "fkpl")
        .aliases(&["反馈中心频率", "feedback frequency"])
        .tags(&["privacy"])
        .uri("ms-settings:privacy-feedback")
        .status(Native).risk(Low).perm(User)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("always", "始终", "Always"),
                    opt("auto", "自动", "Automatically"),
                    opt("never", "从不", "Never"),
                ],
            },
            SettingValue::String("auto".to_string()),
        )
        .hint(r"HKCU\SOFTWARE\Microsoft\Siuf\Rules PeriodInNanoSeconds / NumberOfSIUFInPeriod")
        .build(),

        ItemBuilder::new(
            "privacy.search_permissions",
            "搜索权限",
            "Search permissions",
            "应用内开关：是否保存设备搜索历史",
            PrivacyAndSecurity, "搜索权限", "Search permissions",
        )
        .pinyin("sousuo quanxian", "ssqx")
        .aliases(&["Windows 搜索", "安全搜索", "search permissions"])
        .tags(&["privacy", "search"])
        .uri("ms-settings:search-permissions")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsDeviceSearchHistoryEnabled")
        .note("Native：设备搜索历史（IsDeviceSearchHistoryEnabled）。网页结果/云内容见 privacy.search_web_results 与 search_cloud_*。")
        .build(),

        ItemBuilder::new(
            "privacy.search_highlights",
            "搜索亮点",
            "Search highlights",
            "在搜索框中显示搜索亮点与动态内容（IsDynamicSearchBoxEnabled）",
            PrivacyAndSecurity, "搜索权限", "Search permissions",
        )
        .pinyin("sousuo liangdian", "ssld")
        .aliases(&["搜索亮点", "Search highlights", "IsDynamicSearchBoxEnabled", "动态搜索框"])
        .tags(&["privacy", "search"])
        .uri("ms-settings:search")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsDynamicSearchBoxEnabled")
        .note("Native：写入 IsDynamicSearchBoxEnabled 并回读。与任务栏搜索框亮点为同一用户偏好键。")
        .source_hint(r"SearchSettings\IsDynamicSearchBoxEnabled")
        .build(),

    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_14(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "privacy.search_web_results",
            "在 Windows 搜索中显示网页结果",
            "Show web results in Windows Search",
            "关闭后任务栏/开始搜索不再提供 Bing 网页建议（对应搜索权限中的网页结果）",
            PrivacyAndSecurity, "搜索权限", "Search permissions",
        )
        .pinyin("sousuo wangye jieguo bing", "sswy")
        .aliases(&["网页结果", "Bing 搜索", "web search", "BingSearchEnabled", "搜索网页"])
        .tags(&["privacy", "search"])
        .uri("ms-settings:search")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Search\BingSearchEnabled")
        .note("Native：写入 BingSearchEnabled 并回读。策略键 ConnectedSearchUseWeb 若被 MDM/GPO 锁定则以策略为准。")
        .source_hint("HKCU Search\\BingSearchEnabled")
        .build(),

        ItemBuilder::new(
            "privacy.search_cloud_msa",
            "搜索 Microsoft 账户云内容",
            "Search Microsoft account cloud content",
            "是否在 Windows 搜索中包含 Microsoft 账户云内容",
            PrivacyAndSecurity, "搜索权限", "Search permissions",
        )
        .pinyin("sousuo microsoft zhanghu yun neirong", "ssmsa")
        .aliases(&["云内容", "MSA 云搜索", "IsMSACloudSearchEnabled"])
        .tags(&["privacy", "search"])
        .uri("ms-settings:search")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsMSACloudSearchEnabled")
        .note("Native：写入并回读 IsMSACloudSearchEnabled")
        .source_hint("HKCU SearchSettings")
        .build(),

        ItemBuilder::new(
            "privacy.search_cloud_aad",
            "搜索工作或学校账户云内容",
            "Search work or school account cloud content",
            "是否在 Windows 搜索中包含工作或学校（AAD）账户云内容",
            PrivacyAndSecurity, "搜索权限", "Search permissions",
        )
        .pinyin("sousuo gongzuo xuexiao yun neirong aad", "ssaad")
        .aliases(&["AAD 云搜索", "工作账户搜索", "IsAADCloudSearchEnabled"])
        .tags(&["privacy", "search"])
        .uri("ms-settings:search")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsAADCloudSearchEnabled")
        .note("Native：写入并回读 IsAADCloudSearchEnabled")
        .source_hint("HKCU SearchSettings")
        .build(),

        ItemBuilder::new(
            "privacy.search_windows",
            "搜索 Windows",
            "Searching Windows",
            "应用内查看索引包含/排除路径，并可排除或重新包含路径、请求重建索引",
            PrivacyAndSecurity, "搜索 Windows", "Searching Windows",
        )
        .pinyin("sousuo windows suoyin", "sswin")
        .aliases(&["搜索索引", "索引选项", "search indexing", "排除文件夹"])
        .tags(&["privacy", "search"])
        .uri("ms-settings:cortana-windowssearch")
        .status(Managed).risk(Medium).perm(Admin)
        .control(SettingControl::Action { action_label: "刷新索引范围".to_string() }, SettingValue::String("refresh".to_string()))
        .hint(r"ISearchCrawlScopeManager AddUserScopeRule+SaveAll + IncludedInCrawlScope readback; list=EnumerateScopeRules or WorkingSetRules mirror; open=srchadmin fallback")
        .note("Managed：写入经 ISearchCrawlScopeManager（非直接改注册表）；列举优先 EnumerateScopeRules，失败时只读 WorkingSetRules 持久化镜像；rebuild 经 Search API；open/srchadmin 仅为文件类型等后备")
        .build(),

        ItemBuilder::new(
            "accounts.dynamic_lock",
            "动态锁",
            "Dynamic lock",
            "离开时当配对手机断开蓝牙则自动锁定 Windows",
            Accounts, "登录选项", "Sign-in options",
        )
        .pinyin("dongtai suo", "dts")
        .aliases(&["动态锁定", "dynamic lock"])
        .tags(&["accounts", "security"])
        .uri("ms-settings:signinoptions")
        .status(Native).risk(Medium).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon EnableGoodbye")
        .note("依赖已配对手机；完整配对向导仍在系统登录选项")
        .build(),


        ItemBuilder::new(
            "accounts.signin_info_restart",
            "使用我的登录信息在更新或重启后自动完成设备设置",
            "Use my sign-in info to finish setup after update or restart",
            "更新或重启后使用当前登录信息自动完成设置（ARSO）。关闭后对应机器策略 DisableAutomaticRestartSignOn=1",
            Accounts, "登录选项", "Sign-in options",
        )
        .pinyin("denglu xinxi zidong wancheng shezhi", "dlxx")
        .aliases(&["登录信息", "更新后自动登录", "ARSO", "DisableAutomaticRestartSignOn", "sign-in info after restart"])
        .tags(&["accounts", "security"])
        .uri("ms-settings:signinoptions")
        .status(Native).risk(Medium).perm(Admin).recoverable(true).policy_may_lock()
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\DisableAutomaticRestartSignOn (0=允许/开, 1=禁用/关)")
        .note("Native：写入全机组策略键 Policies\\System\\DisableAutomaticRestartSignOn（需管理员，可能导致系统设置显示「某些设置由你的组织管理」）。恢复时若修改前原值不存在将删除该策略值。")
        .source_hint("Policies\\System\\DisableAutomaticRestartSignOn")
        .build(),

        ItemBuilder::new(
            "personalization.taskbar_corner_overflow",
            "任务栏角溢出 / 其他系统托盘图标",
            "Taskbar corner overflow",
            "应用内枚举托盘图标，并可钉选到任务栏角或放回溢出区（IsPromoted）",
            Personalization, "任务栏", "Taskbar",
        )
        .pinyin("renwulan jiao yichu tuopan", "rwlj")
        .aliases(&["系统托盘", "通知区域图标", "corner overflow", "托盘图标"])
        .tags(&["taskbar"])
        .uri("ms-settings:taskbar")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Action { action_label: "刷新托盘图标".into() }, SettingValue::String("refresh".into()))
        .hint(r"HKCU\Control Panel\NotifyIconSettings\*\IsPromoted")
        .note("Managed：读写 IsPromoted；系统任务栏页仍可作后备")
        .build(),

        ItemBuilder::new(
            "apps.advanced_app_settings",
            "高级应用设置",
            "Advanced app settings",
            "应用内选择应用安装来源（Anywhere / PreferStore / StoreOnly）",
            Apps, "高级应用设置", "Advanced app settings",
        )
        .pinyin("gaoji yingyong shezhi", "gjyy")
        .aliases(&["应用归档", "随处安装", "advanced app settings"])
        .tags(&["apps"])
        .uri("ms-settings:appsfeatures")
        .status(Native).risk(Medium).perm(Admin)
        .control(SettingControl::Select {
            options: vec![
                opt("Anywhere", "任何来源", "Anywhere"),
                opt("PreferStore", "优先 Microsoft Store", "Prefer Store"),
                opt("StoreOnly", "仅 Microsoft Store", "Store only"),
            ],
        }, SettingValue::String("Anywhere".into()))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\AicEnabled")
        .note("Native：AicEnabled；应用归档等其余高级项仍可回落系统页")
        .build(),


        ItemBuilder::new(
            "apps.default_terminal",
            "默认终端应用程序",
            "Default terminal application",
            "选择 Windows 控制台主机、Windows 终端，或让 Windows 决定",
            Apps, "高级应用设置", "Advanced app settings",
        )
        .pinyin("moren zhongduan yingyong", "mrzd")
        .aliases(&["默认终端", "Windows Terminal", "Console Host", "DelegationConsole", "default terminal"])
        .tags(&["apps", "terminal"])
        .uri("ms-settings:developers")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select {
            options: vec![
                opt("auto", "让 Windows 决定", "Let Windows decide"),
                opt("console_host", "Windows 控制台主机", "Windows Console Host"),
                opt("windows_terminal", "Windows 终端", "Windows Terminal"),
            ],
        }, SettingValue::String("auto".into()))
        .hint(r"HKCU\Console\%Startup DelegationConsole + DelegationTerminal (GUID)")
        .note("Native：写入 DelegationConsole/DelegationTerminal 并回读。需已安装对应终端；未安装 Windows 终端时选它可能无法生效。")
        .source_hint("Console\\\\%Startup")
        .build(),


        ItemBuilder::new(
            "devices.connected_devices",
            "已连接的设备",
            "Connected devices",
            "应用内只读列出当前存在的 PnP 设备（名称与实例 ID）",
            BluetoothAndDevices, "设备", "Devices",
        )
        .pinyin("yilianjie shebei", "yljsb")
        .aliases(&["连接的设备", "添加设备", "connected devices"])
        .tags(&["devices"])
        .uri("ms-settings:bluetooth")
        .status(Managed).risk(Medium).perm(Admin).recoverable(true)
        .control(SettingControl::Text { placeholder: "refresh 或 enable:<实例ID> / disable:<实例ID>".into() }, SettingValue::String("refresh".into()))
        .hint(r"SetupDiGetClassDevsW + CM_Enable/Disable_DevNode")
        .note("Managed：枚举即插即用设备并可启停；删除设备不在此执行。")
        .build(),

        ItemBuilder::new(
            "network.metered_connection",
            "按流量计费的连接",
            "Metered connection",
            "将以太网或 WLAN 默认媒体成本设为按流量计费（限制后台下载）",
            NetworkAndInternet, "高级网络设置", "Advanced network settings",
        )
        .pinyin("an liuliang jifei", "alljf")
        .aliases(&["按流量计费", "计量连接", "metered", "节省流量"])
        .tags(&["network"])
        .uri("ms-settings:network-advancedsettings")
        .status(Managed).risk(Medium).perm(Admin)
        .control(SettingControl::Action { action_label: "刷新计费状态".into() }, SettingValue::String("refresh".into()))
        .hint(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\NetworkList\DefaultMediaCost")
        .note("Managed：DefaultMediaCost（通常需管理员）；单个 WLAN 配置文件的计费开关仍可回落系统页")
        .build(),

        ItemBuilder::new(
            "system.battery_saver",
            "节能模式阈值（电池）",
            "Battery saver threshold",
            "设置电池电量低于多少时启用节能（powercfg ESBATTTHRESHOLD）",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("jieneng moshi dianchi", "jnms")
        .aliases(&["电池节省", "节能", "battery saver", "省电"])
        .tags(&["power", "battery"])
        .uri("ms-settings:batterysaver")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Action { action_label: "刷新节能状态".into() }, SettingValue::String("refresh".into()))
        .hint(r"powercfg /setdcvalueindex SCHEME_CURRENT SUB_ENERGYSAVER ESBATTTHRESHOLD")
        .note("Managed：写 DC 阈值并 setactive；立即开关节能视系统电源 UI 而定")
        .build(),


        ItemBuilder::new(
            "system.battery_percentage",
            "在任务栏上显示电池电量百分比",
            "Show battery percentage on the taskbar",
            "在系统托盘电池图标旁显示剩余电量百分比（笔记本等有电池设备）",
            System, "电源和电池", "Power & Battery",
        )
        .pinyin("renwulan dianchi baifenbi", "dcb")
        .aliases(&["电池百分比", "电量百分比", "IsBatteryPercentageEnabled", "battery percentage"])
        .tags(&["power", "battery", "taskbar"])
        .uri("ms-settings:batterysaver")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\IsBatteryPercentageEnabled")
        .note("Native：写入 IsBatteryPercentageEnabled 并回读。台式机无电池时开关仍可写，界面可能不显示百分比。")
        .source_hint("Explorer\\Advanced\\IsBatteryPercentageEnabled")
        .build(),


        ItemBuilder::new(
            "personalization.start_folders",
            "开始菜单文件夹快捷方式",
            "Start menu folders",
            "控制开始菜单中设置、文件资源管理器等文件夹入口是否显示",
            Personalization, "开始", "Start",
        )
        .pinyin("kaishi caidan wenjianjia", "kscd")
        .aliases(&["开始菜单文件夹", "开始文件夹", "start folders"])
        .tags(&["start"])
        .uri("ms-settings:personalization-start")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Select {
            options: vec![
                opt("none", "不显示文件夹", "None"),
                opt("settings", "设置", "Settings"),
                opt("explorer", "文件资源管理器", "File Explorer"),
                opt("docs", "文档", "Documents"),
                opt("downloads", "下载", "Downloads"),
            ],
        }, SettingValue::String("settings".into()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced Start_Show* values")
        .note("Native：Start_Show* 注册表；完整多选文件夹列表仍可回落系统开始页")
        .build(),

        ItemBuilder::new(
            "time.language_features",
            "语言功能包",
            "Language features",
            "只读列出首选 UI 语言与已安装语言配置",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("yuyan gongneng bao", "yygb")
        .aliases(&["语言包", "可选语言功能", "language pack"])
        .tags(&["language"])
        .uri("ms-settings:regionlanguage")
        .status(Managed).risk(High).perm(Admin).recoverable(false)
        .control(SettingControl::Text { placeholder: "refresh 或 install:<Language.*Capability> / remove:<...>".into() }, SettingValue::String("refresh".into()))
        .hint(r"dism /online /get-capabilities|/add-capability|/remove-capability")
        .note("Managed：DISM 列出/安装/移除 Language.* 功能包；安装不可从历史简单撤销。")
        .build(),

        ItemBuilder::new(
            "time.additional_clocks",
            "附加时钟",
            "Additional clocks",
            "配置最多两个附加时钟（显示名与时区索引）",
            TimeAndLanguage, "日期和时间", "Date & time",
        )
        .pinyin("fujia shizhong", "fjsz")
        .aliases(&["附加时钟", "多时钟", "additional clock"])
        .tags(&["time", "clock"])
        .uri("ms-settings:dateandtime")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Text { placeholder: "1:1:名称:TzIndex".into() }, SettingValue::String("1:0::0".into()))
        .hint(r"HKCU\Control Panel\TimeDate\AdditionalClocks\{1|2}")
        .note("Native：写入附加时钟 Enable/DisplayName/TzIndex 并读回")
        .source_hint("附加时钟注册表")
        .build(),

        ItemBuilder::new(
            "system.computer_name",
            "设备名称（计算机名）",
            "Device / computer name",
            "显示当前/待生效计算机名；可 rename:<新名> 重命名（需管理员，重启后生效，本应用不会自动重启）",
            System, "系统信息", "About",
        )
        .pinyin("shebei mingcheng jisuanji ming", "sbmc")
        .aliases(&["计算机名", "设备名称", "改电脑名", "rename pc", "computer name", "jisuanjiming"])
        .tags(&["system", "about"])
        .uri("ms-settings:about")
        .status(Managed).risk(High).perm(Admin).recoverable(true).requires_restart()
        .control(SettingControl::Text { placeholder: "rename:NEW-NAME".into() }, SettingValue::String("refresh".into()))
        .hint(r"Rename-Computer + HKLM\SYSTEM\CurrentControlSet\Control\ComputerName")
        .note("Managed：Rename-Computer -Force，不带 -Restart；历史可再 rename 回旧名。读回区分 active/configured。")
        .source_hint("ComputerName / ActiveComputerName")
        .build(),

        ItemBuilder::new(
            "accounts.passkeys",
            "通行密钥 / Passkeys",
            "Passkeys",
            "列出本机 WebAuthn/Ngc 等可读线索；创建或删除通行密钥仍走系统登录选项",
            Accounts, "登录选项", "Sign-in options",
        )
        .pinyin("tongxing miyue passkey", "txmy")
        .aliases(&["通行密钥", "passkey", "WebAuthn", "无密码"])
        .tags(&["accounts", "security"])
        .uri("ms-settings:signinoptions")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("passkeys".into()))
        .hint(r"WebAuthn registry + Ngc container listing")
        .note("ReadOnly：可列出本地线索与条目名；不在应用内创建或删除通行密钥")
        .source_hint("本地可读存储线索")
        .build(),

        ItemBuilder::new(
            "apps.app_execution_aliases",
            "应用执行别名",
            "App execution aliases",
            r"列出 %LOCALAPPDATA%\Microsoft\WindowsApps 下的别名桩；启用/禁用仍走系统页（无稳定可验证写路径）",
            Apps, "高级应用设置", "Advanced app settings",
        )
        .pinyin("yingyong zhixing bieming", "yyzxbm")
        .aliases(&["应用执行别名", "execution alias", "WindowsApps", "python.exe 别名"])
        .tags(&["apps"])
        .uri("ms-settings:appsfeatures-app")
        .status(Managed).risk(Low).perm(User)
        .control(SettingControl::Action { action_label: "刷新别名列表".into() }, SettingValue::String("refresh".into()))
        .hint(r"%LOCALAPPDATA%\Microsoft\WindowsApps\*.exe")
        .note("Managed：仅 refresh 列举；不假装能可靠开关别名")
        .source_hint("WindowsApps 目录")
        .build(),

        ItemBuilder::new(
            "accounts.linked_devices",
            "已链接的设备",
            "Linked devices",
            "只读探测 Phone Link / CDP / CrossDevice 本地线索；配对向导仍走系统",
            Accounts, "已链接的设备", "Linked devices",
        )
        .pinyin("yilianjie de shebei", "yljsb")
        .aliases(&["已链接的设备", "手机连接", "linked devices", "continuity"])
        .tags(&["accounts", "phone"])
        .uri("ms-settings:mobile-devices")
        .status(StatusReadOnly).risk(Low).perm(PermReadOnly).recoverable(false)
        .control(SettingControl::ReadOnly, SettingValue::String("linked_devices".into()))
        .hint("PhoneExperienceHost / CDP / CrossDevice / TaskFlow")
        .note("ReadOnly：本地线索；不假装完成云端配对")
        .source_hint("本地包与 CDP 线索")
        .build(),

        ItemBuilder::new(
            "privacy.presence_sensing",
            "状态感知 / 人体存在感应",
            "Presence sensing",
            "读写 CapabilityAccessManager humanPresence 同意值（Allow/Deny）",
            PrivacyAndSecurity, "应用权限", "App permissions",
        )
        .pinyin("zhuangtai ganzhi renti cunzai", "ztgz")
        .aliases(&["状态感知", "人体感应", "presence sensing", "human presence"])
        .tags(&["privacy", "sensors"])
        .uri("ms-settings:privacy-presence")
        .status(Native).risk(Low).perm(User)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKCU\...\ConsentStore\humanPresence\Value")
        .note("Native：Allow/Deny 同意存储；具体传感器硬件能力因设备而异")
        .source_hint("ConsentStore humanPresence")
        .build(),

        ItemBuilder::new(
            "accessibility.keyboard_page",
            "辅助功能键盘",
            "Accessibility keyboard",
            "应用内切换粘滞键/筛选键/切换键（SystemParametersInfo 写入并回读）；同分项 Native 开关仍可用",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("fuzhu gongneng jianpan", "fzgjp")
        .aliases(&["辅助功能键盘", "键盘辅助", "sticky keys page", "accessibility keyboard"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Managed).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Text { placeholder: "sticky:on | filter:off | toggle:on | refresh".into() }, SettingValue::String("refresh".into()))
        .hint("SPI_SETSTICKYKEYS / FILTERKEYS / TOGGLEKEYS + verify GET; commands sticky:/filter:/toggle:")
        .note("Managed：真实 SPI 写入并回读；历史可按操作前汇总恢复对应开关。系统页仅作后备。")
        .source_hint("SystemParametersInfo accessibility keyboard flags")
        .build(),

        ItemBuilder::new(
            "gaming.xbox_networking",
            "Xbox 网络",
            "Xbox networking",
            "应用内检测 Internet、Xbox Live 连通性、Teredo/NAT 状态与 Xbox 服务，并支持一键修复 Teredo 与网络",
            Gaming, "Xbox 网络", "Xbox networking",
        )
        .pinyin("xbox wangluo", "xbox")
        .aliases(&["Xbox", "NAT", "Teredo", "xbox networking"])
        .tags(&["gaming"])
        .uri("ms-settings:gaming-xboxnetworking")
        .status(Managed).risk(Low).perm(User).recoverable(false)
        .control(SettingControl::Action { action_label: "重新检测".to_string() }, SettingValue::String("check".to_string()))
        .hint(r"netsh interface teredo show/set state + XboxNetApiSvc/iphlpsvc/XblAuthManager/XblGameSave + xboxlive.com:443")
        .note("Managed：应用内直接检测 Teredo、NAT、Xbox Live 连通性与相关系统服务状态，并可一键重置 Teredo 与启动服务。")
        .build(),


    ]);
}
#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_15(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "devices.let_windows_manage_default_printer",
            "让 Windows 管理默认打印机",
            "Let Windows manage my default printer",
            "自动将最近使用的打印机设为默认打印机（LegacyDefaultPrinterMode，0=开启/1=关闭）",
            BluetoothAndDevices, "打印机和扫描仪", "Printers & scanners",
        )
        .pinyin("rang windows guanli moren dayinji", "mrdyj")
        .aliases(&["默认打印机", "LegacyDefaultPrinterMode", "manage default printer"])
        .tags(&["devices", "printers"])
        .uri("ms-settings:printers")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\Windows\LegacyDefaultPrinterMode")
        .note("Native：写入 LegacyDefaultPrinterMode（0=自动管理/1=手动）并回读为开关语义。")
        .source_hint(r"Windows\LegacyDefaultPrinterMode")
        .build(),

        ItemBuilder::new(
            "time.first_day_of_week",
            "一周的第一天",
            "First day of week",
            "设置系统日历每周起始日（Control Panel\\International\\iFirstDayOfWeek，0=周一…6=周日）",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("yizhou de diyitian xingqi", "yzdy")
        .aliases(&["每周第一天", "iFirstDayOfWeek", "first day of week"])
        .tags(&["time", "region"])
        .uri("ms-settings:regionformatting")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("0", "星期一", "Monday"),
                    opt("1", "星期二", "Tuesday"),
                    opt("2", "星期三", "Wednesday"),
                    opt("3", "星期四", "Thursday"),
                    opt("4", "星期五", "Friday"),
                    opt("5", "星期六", "Saturday"),
                    opt("6", "星期日", "Sunday"),
                ],
            },
            SettingValue::String("0".to_string()),
        )
        .hint(r"HKCU\Control Panel\International\iFirstDayOfWeek")
        .note("Native：写入 iFirstDayOfWeek（REG_SZ 0–6）并回读。")
        .source_hint(r"International\iFirstDayOfWeek")
        .build(),

        ItemBuilder::new(
            "time.short_time_format",
            "短时间格式",
            "Short time format",
            "设置任务栏与系统界面使用的短时间格式（24 小时制或 12 小时制；sShortTime）",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("duan shijian geshi 24 xiaoshi", "dsjgs")
        .aliases(&["时间格式", "24小时制", "12小时制", "sShortTime", "short time"])
        .tags(&["time", "region"])
        .uri("ms-settings:regionformatting")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("HH:mm", "HH:mm（24 小时补零）", "HH:mm (24-hour)"),
                    opt("H:mm", "H:mm（24 小时）", "H:mm (24-hour)"),
                    opt("h:mm tt", "h:mm tt（12 小时）", "h:mm tt (12-hour)"),
                    opt("hh:mm tt", "hh:mm tt（12 小时补零）", "hh:mm tt (12-hour)"),
                ],
            },
            SettingValue::String("HH:mm".to_string()),
        )
        .hint(r"HKCU\Control Panel\International\sShortTime")
        .note("Native：写入 sShortTime 并回读。")
        .source_hint(r"International\sShortTime")
        .build(),

        ItemBuilder::new(
            "time.short_date_format",
            "短日期格式",
            "Short date format",
            "设置任务栏与资源管理器显示的短日期格式（Control Panel\\International\\sShortDate）",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("duan riqi geshi", "drqgs")
        .aliases(&["日期格式", "sShortDate", "short date"])
        .tags(&["time", "region"])
        .uri("ms-settings:regionformatting")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("yyyy/M/d", "yyyy/M/d（2026/12/25）", "yyyy/M/d"),
                    opt("yyyy-MM-dd", "yyyy-MM-dd（ISO 2026-12-25）", "yyyy-MM-dd"),
                    opt("M/d/yyyy", "M/d/yyyy（12/25/2026）", "M/d/yyyy"),
                    opt("dd/MM/yyyy", "dd/MM/yyyy（25/12/2026）", "dd/MM/yyyy"),
                ],
            },
            SettingValue::String("yyyy/M/d".to_string()),
        )
        .hint(r"HKCU\Control Panel\International\sShortDate")
        .note("Native：写入 sShortDate 并回读。")
        .source_hint(r"International\sShortDate")
        .build(),

        ItemBuilder::new(
            "time.measurement_system",
            "度量衡系统",
            "Measurement system",
            "选择公制（Metric）或美制（U.S.）单位（Control Panel\\International\\iMeasure）",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("duliangheng xitong gongzhi meizhi", "dlhxt")
        .aliases(&["公制", "美制", "iMeasure", "measurement system"])
        .tags(&["time", "region"])
        .uri("ms-settings:regionformatting")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("metric", "公制（Metric）", "Metric"),
                    opt("us", "美制（U.S.）", "U.S."),
                ],
            },
            SettingValue::String("metric".to_string()),
        )
        .hint(r"HKCU\Control Panel\International\iMeasure")
        .note("Native：写入 iMeasure（0=公制 / 1=美制）并回读。")
        .source_hint(r"International\iMeasure")
        .build(),

        ItemBuilder::new(
            "accessibility.magnifier_increment",
            "放大镜缩放增量",
            "Magnifier zoom increment",
            "每次按 Win++ / Win+- 时的放大镜缩放步进百分比（5%–400%；ZoomIncrement）",
            Accessibility, "放大镜", "Magnifier",
        )
        .pinyin("fangdajing suofang zengliang bujin", "fdjzl")
        .aliases(&["放大镜步进", "ZoomIncrement", "zoom increment"])
        .tags(&["accessibility", "magnifier"])
        .uri("ms-settings:easeofaccess-magnifier")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("5", "5%", "5%"),
                    opt("10", "10%", "10%"),
                    opt("25", "25%", "25%"),
                    opt("50", "50%", "50%"),
                    opt("100", "100%（默认）", "100%"),
                    opt("200", "200%", "200%"),
                    opt("400", "400%", "400%"),
                ],
            },
            SettingValue::String("100".to_string()),
        )
        .hint(r"HKCU\Software\Microsoft\ScreenMagnifier\ZoomIncrement")
        .note("Native：写入 ScreenMagnifier\\ZoomIncrement 并回读。")
        .source_hint(r"ScreenMagnifier\ZoomIncrement")
        .build(),

        ItemBuilder::new(
            "system.remote_assistance",
            "允许远程协助连接到这台计算机",
            "Allow Remote Assistance connections to this computer",
            "开启或关闭 Windows 远程协助连接（Remote Assistance\\fAllowToGetHelp；需管理员）",
            System, "远程桌面", "Remote Desktop",
        )
        .pinyin("yuancheng xiezhu lianjie", "ycxz")
        .aliases(&["远程协助", "fAllowToGetHelp", "remote assistance"])
        .tags(&["system", "remote"])
        .uri("ms-settings:remotedesktop")
        .status(Native).risk(High).perm(Admin).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\Remote Assistance\fAllowToGetHelp")
        .note("Native（Admin）：写入 fAllowToGetHelp（0/1）并回读。与远程桌面 RDP（system.remote_desktop）独立。")
        .source_hint(r"Remote Assistance\fAllowToGetHelp")
        .build(),

        ItemBuilder::new(
            "network.proxy_bypass_local",
            "对本地（Intranet）地址不使用代理服务器",
            "Don't use the proxy server for local (intranet) addresses",
            "在 Internet Settings\\ProxyOverride 中保留已有例外并增删 <local> 标记",
            NetworkAndInternet, "代理", "Proxy",
        )
        .pinyin("bendi dizhi bu shiyong daili", "bddl")
        .aliases(&["跳过本地代理", "ProxyOverride", "<local>", "bypass proxy for local"])
        .tags(&["network", "proxy"])
        .uri("ms-settings:network-proxy")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ProxyOverride (<local>)")
        .note("Native：仅增删 ProxyOverride 中的 <local> 项，保留其他已配置的代理例外主机，并回读校验。")
        .source_hint(r"Internet Settings\ProxyOverride")
        .build(),
    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_16(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    let power_btn_opts = || {
        vec![
            opt("do_nothing", "不采取任何操作", "Do nothing"),
            opt("sleep", "睡眠", "Sleep"),
            opt("hibernate", "休眠", "Hibernate"),
            opt("shutdown", "关机", "Shut down"),
        ]
    };
    items.extend([
        ItemBuilder::new(
            "system.power_button_action",
            "接通电源时按电源按钮的操作",
            "Power button action (plugged in)",
            "接通交流电源时按下机身电源键的动作（powercfg SUB_BUTTONS PBUTTONACTION AC）",
            System, "电源和电池", "Power & battery",
        )
        .pinyin("jietong dianyuan an dianyuan anniu", "dyan")
        .aliases(&["电源按钮", "PBUTTONACTION", "power button action", "电源键"])
        .tags(&["system", "power"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Medium).perm(User).recoverable(true)
        .control(SettingControl::Select { options: power_btn_opts() }, SettingValue::String("shutdown".into()))
        .hint(r"powercfg /setacvalueindex SCHEME_CURRENT SUB_BUTTONS PBUTTONACTION")
        .note("Native：通过 powercfg 写入交流电源下 PBUTTONACTION（0/1/2/3）并激活当前方案后回读。")
        .source_hint("powercfg PBUTTONACTION AC")
        .build(),

        ItemBuilder::new(
            "system.power_button_action_battery",
            "使用电池时按电源按钮的操作",
            "Power button action (on battery)",
            "使用电池时按下机身电源键的动作（powercfg SUB_BUTTONS PBUTTONACTION DC）",
            System, "电源和电池", "Power & battery",
        )
        .pinyin("shiyong dianchi an dianyuan anniu", "dcdyan")
        .aliases(&["电池电源按钮", "PBUTTONACTION DC", "power button battery"])
        .tags(&["system", "power"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Medium).perm(User).recoverable(true)
        .control(SettingControl::Select { options: power_btn_opts() }, SettingValue::String("sleep".into()))
        .hint(r"powercfg /setdcvalueindex SCHEME_CURRENT SUB_BUTTONS PBUTTONACTION")
        .note("Native：通过 powercfg 写入电池模式下 PBUTTONACTION（0/1/2/3）并激活当前方案后回读。")
        .source_hint("powercfg PBUTTONACTION DC")
        .build(),

        ItemBuilder::new(
            "system.sleep_button_action",
            "接通电源时按睡眠按钮的操作",
            "Sleep button action (plugged in)",
            "接通交流电源时按下睡眠键的动作（powercfg SUB_BUTTONS SBUTTONACTION AC）",
            System, "电源和电池", "Power & battery",
        )
        .pinyin("jietong dianyuan an shuimian anniu", "sman")
        .aliases(&["睡眠按钮", "SBUTTONACTION", "sleep button action"])
        .tags(&["system", "power"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select { options: power_btn_opts() }, SettingValue::String("sleep".into()))
        .hint(r"powercfg /setacvalueindex SCHEME_CURRENT SUB_BUTTONS SBUTTONACTION")
        .note("Native：通过 powercfg 写入交流电源下 SBUTTONACTION（0/1/2/3）并激活当前方案后回读。")
        .source_hint("powercfg SBUTTONACTION AC")
        .build(),

        ItemBuilder::new(
            "system.sleep_button_action_battery",
            "使用电池时按睡眠按钮的操作",
            "Sleep button action (on battery)",
            "使用电池时按下睡眠键的动作（powercfg SUB_BUTTONS SBUTTONACTION DC）",
            System, "电源和电池", "Power & battery",
        )
        .pinyin("shiyong dianchi an shuimian anniu", "dcsman")
        .aliases(&["电池睡眠按钮", "SBUTTONACTION DC", "sleep button battery"])
        .tags(&["system", "power"])
        .uri("ms-settings:powersleep")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Select { options: power_btn_opts() }, SettingValue::String("sleep".into()))
        .hint(r"powercfg /setdcvalueindex SCHEME_CURRENT SUB_BUTTONS SBUTTONACTION")
        .note("Native：通过 powercfg 写入电池模式下 SBUTTONACTION（0/1/2/3）并激活当前方案后回读。")
        .source_hint("powercfg SBUTTONACTION DC")
        .build(),

        ItemBuilder::new(
            "time.long_time_format",
            "长时间格式",
            "Long time format",
            "设置含秒数的长时间格式（Control Panel\\International\\sTimeFormat）",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("chang shijian geshi", "csjgs")
        .aliases(&["长时间", "sTimeFormat", "long time format"])
        .tags(&["time", "region"])
        .uri("ms-settings:regionformatting")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("HH:mm:ss", "HH:mm:ss（24 小时补零）", "HH:mm:ss (24-hour)"),
                    opt("H:mm:ss", "H:mm:ss（24 小时）", "H:mm:ss (24-hour)"),
                    opt("h:mm:ss tt", "h:mm:ss tt（12 小时）", "h:mm:ss tt (12-hour)"),
                    opt("hh:mm:ss tt", "hh:mm:ss tt（12 小时补零）", "hh:mm:ss tt (12-hour)"),
                ],
            },
            SettingValue::String("HH:mm:ss".into()),
        )
        .hint(r"HKCU\Control Panel\International\sTimeFormat")
        .note("Native：写入 sTimeFormat 并回读。")
        .source_hint(r"International\sTimeFormat")
        .build(),

        ItemBuilder::new(
            "time.long_date_format",
            "长日期格式",
            "Long date format",
            "设置完整长日期显示格式（Control Panel\\International\\sLongDate）",
            TimeAndLanguage, "语言和区域", "Language & region",
        )
        .pinyin("chang riqi geshi", "crqgs")
        .aliases(&["长日期", "sLongDate", "long date format"])
        .tags(&["time", "region"])
        .uri("ms-settings:regionformatting")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("yyyy'年'M'月'd'日'", "yyyy年M月d日", "yyyy'年'M'月'd'日'"),
                    opt("yyyy'年'M'月'd'日', dddd", "yyyy年M月d日, 星期", "yyyy'年'M'月'd'日', dddd"),
                    opt("dddd, MMMM d, yyyy", "dddd, MMMM d, yyyy", "dddd, MMMM d, yyyy"),
                    opt("MMMM d, yyyy", "MMMM d, yyyy", "MMMM d, yyyy"),
                ],
            },
            SettingValue::String("yyyy'年'M'月'd'日'".into()),
        )
        .hint(r"HKCU\Control Panel\International\sLongDate")
        .note("Native：写入 sLongDate 并回读。")
        .source_hint(r"International\sLongDate")
        .build(),

        ItemBuilder::new(
            "accessibility.sticky_keys_lock_twice",
            "按两次修改键以锁定（粘滞键）",
            "Lock modifier keys when pressed twice in a row",
            "连按两次 Ctrl/Alt/Shift/Win 锁定修改键（SPI_SETSTICKYKEYS SKF_TRISTATE）",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("zhanzhijian an liangci suoding", "zzjsd")
        .aliases(&["粘滞键锁定", "SKF_TRISTATE", "sticky keys lock twice"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint("SystemParametersInfoW(SPI_GET/SETSTICKYKEYS SKF_TRISTATE 0x80)")
        .note("Native：通过 SPI_SETSTICKYKEYS 读写 SKF_TRISTATE 位并回读。")
        .source_hint("SPI STICKYKEYS SKF_TRISTATE")
        .build(),

        ItemBuilder::new(
            "accessibility.sticky_keys_turn_off_two_keys",
            "同时按两个键时关闭粘滞键",
            "Turn off Sticky keys when two keys are pressed at once",
            "同时按下修改键和另一键时自动关闭粘滞键（SPI_SETSTICKYKEYS SKF_TWOKEYSOFF）",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("tongshi an liangge jian guanbi zhanzhijian", "zzjgb")
        .aliases(&["两键关闭粘滞键", "SKF_TWOKEYSOFF", "sticky keys two keys off"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint("SystemParametersInfoW(SPI_GET/SETSTICKYKEYS SKF_TWOKEYSOFF 0x100)")
        .note("Native：通过 SPI_SETSTICKYKEYS 读写 SKF_TWOKEYSOFF 位并回读。")
        .source_hint("SPI STICKYKEYS SKF_TWOKEYSOFF")
        .build(),

        ItemBuilder::new(
            "accessibility.mouse_keys_ctrl_shift",
            "按住 Ctrl 加速、Shift 减速（鼠标键）",
            "Hold Ctrl to speed up and Shift to slow down (Mouse keys)",
            "使用数字小键盘移动指针时支持 Ctrl 加速与 Shift 减速（SPI_SETMOUSEKEYS MKF_MODIFIERS）",
            Accessibility, "鼠标", "Mouse",
        )
        .pinyin("shubiaojian ctrl jiasu shift jiansu", "sbjjs")
        .aliases(&["鼠标键变速", "MKF_MODIFIERS", "mouse keys ctrl shift"])
        .tags(&["accessibility", "mouse"])
        .uri("ms-settings:easeofaccess-mouse")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint("SystemParametersInfoW(SPI_GET/SETMOUSEKEYS MKF_MODIFIERS 0x40)")
        .note("Native：通过 SPI_SETMOUSEKEYS 读写 MKF_MODIFIERS 位并回读。")
        .source_hint("SPI MOUSEKEYS MKF_MODIFIERS")
        .build(),

        ItemBuilder::new(
            "accessibility.mouse_keys_numlock_mode",
            "仅在 Num Lock 打开时使用鼠标键",
            "Only use Mouse keys when Num Lock is on",
            "控制鼠标键是否仅在 Num Lock 开启时生效（SPI_SETMOUSEKEYS MKF_REPLACENUMBERS）",
            Accessibility, "鼠标", "Mouse",
        )
        .pinyin("num lock dakai shiyong shubiaojian", "sbjnl")
        .aliases(&["鼠标键 NumLock", "MKF_REPLACENUMBERS", "mouse keys numlock"])
        .tags(&["accessibility", "mouse"])
        .uri("ms-settings:easeofaccess-mouse")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint("SystemParametersInfoW(SPI_GET/SETMOUSEKEYS MKF_REPLACENUMBERS 0x80)")
        .note("Native：通过 SPI_SETMOUSEKEYS 读写 MKF_REPLACENUMBERS 位并回读。")
        .source_hint("SPI MOUSEKEYS MKF_REPLACENUMBERS")
        .build(),

        ItemBuilder::new(
            "personalization.desktop_show_icons",
            "显示桌面图标",
            "Show desktop icons",
            "显示或隐藏整个桌面上的图标（Explorer\\Advanced\\HideIcons，0=显示/1=隐藏）",
            Personalization, "主题", "Themes",
        )
        .pinyin("xianshi zhuomian tubiao yincang", "xszmtb")
        .aliases(&["隐藏桌面图标", "HideIcons", "show desktop icons"])
        .tags(&["personalization", "desktop"])
        .uri("ms-settings:personalization")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\HideIcons")
        .note("Native：写入 HideIcons（0=显示/1=隐藏）并回读为开关语义。即时刷新可能需重启资源管理器或右键刷新桌面。")
        .source_hint(r"Explorer\Advanced\HideIcons")
        .build(),
    ]);
}

#[inline(never)]
#[allow(unused_imports)]
fn push_catalog_chunk_17(items: &mut Vec<SettingItem>) {
    use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly as StatusReadOnly, Unsupported, Uri};
    use PermissionScope::{Admin, ReadOnly as PermReadOnly, User};
    use RiskLevel::*;
    use SettingCategory::*;
    items.extend([
        ItemBuilder::new(
            "network.proxy_pac_url",
            "代理自动配置脚本地址（PAC）",
            "Proxy auto-configuration script URL (PAC)",
            "设置或清空 Internet Settings\\AutoConfigURL（留空表示删除脚本地址）",
            NetworkAndInternet, "代理", "Proxy",
        )
        .pinyin("daili zidong peizhi jiaoben pac", "dlpac")
        .aliases(&["PAC 脚本", "AutoConfigURL", "自动配置脚本", "proxy script"])
        .tags(&["network", "proxy"])
        .uri("ms-settings:network-proxy")
        .status(Native).risk(Medium).perm(User).recoverable(true)
        .control(SettingControl::Text { placeholder: "http://127.0.0.1:7890/pac（留空清除）".into() }, SettingValue::String(String::new()))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\AutoConfigURL")
        .note("Native：写入或删除 AutoConfigURL 并回读校验。")
        .source_hint(r"Internet Settings\AutoConfigURL")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_show_status_bar",
            "资源管理器显示状态栏",
            "Show status bar in File Explorer",
            "在文件资源管理器底部显示项目数与选中大小状态栏（Explorer\\Advanced\\ShowStatusBar）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("ziyuan guanliqi xianshi zhuangtailan", "zyztl")
        .aliases(&["状态栏", "ShowStatusBar", "explorer status bar"])
        .tags(&["personalization", "explorer"])
        .uri("ms-settings:personalization")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowStatusBar")
        .note("Native：写入 ShowStatusBar（0/1）并回读。")
        .source_hint(r"Explorer\Advanced\ShowStatusBar")
        .build(),

        ItemBuilder::new(
            "personalization.explorer_auto_type_behavior",
            "在资源管理器列表视图键入时的操作",
            "When typing into list view in File Explorer",
            "决定在文件夹内直接打字时是定位选中项还是输入搜索框（Explorer\\Advanced\\TypeAhead）",
            Personalization, "文件资源管理器", "File Explorer",
        )
        .pinyin("ziyuan guanliqi jianru caozuo sousuo", "zyjr")
        .aliases(&["列表键入", "TypeAhead", "type into search box"])
        .tags(&["personalization", "explorer"])
        .uri("ms-settings:personalization")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(
            SettingControl::Select {
                options: vec![
                    opt("select", "在视图中选择键入的项（默认）", "Select the typed item in the view"),
                    opt("search", "自动键入到搜索框中", "Automatically type into the Search Box"),
                ],
            },
            SettingValue::String("select".into()),
        )
        .hint(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TypeAhead")
        .note("Native：写入 TypeAhead（0=选中项 / 1=键入搜索框）并回读。")
        .source_hint(r"Explorer\Advanced\TypeAhead")
        .build(),

        ItemBuilder::new(
            "accessibility.high_contrast_hotkey",
            "高对比度键盘快捷方式（左 Alt+左 Shift+PrtScn）",
            "Keyboard shortcut for Contrast themes",
            "允许使用左 Alt + 左 Shift + Print Screen 切换对比度主题（SPI_SETHIGHCONTRAST HCF_HOTKEYACTIVE）",
            Accessibility, "对比度主题", "Contrast themes",
        )
        .pinyin("gaoduibidu kuaijie jianpan", "gdbdkj")
        .aliases(&["对比度快捷键", "HCF_HOTKEYACTIVE", "high contrast shortcut"])
        .tags(&["accessibility", "vision"])
        .uri("ms-settings:easeofaccess-highcontrast")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint("SystemParametersInfoW(SPI_GET/SETHIGHCONTRAST HCF_HOTKEYACTIVE 0x4)")
        .note("Native：通过 SPI_SETHIGHCONTRAST 读写 HCF_HOTKEYACTIVE 位并回读。")
        .source_hint("SPI HIGHCONTRAST HCF_HOTKEYACTIVE")
        .build(),

        ItemBuilder::new(
            "accessibility.mouse_keys_hotkey",
            "鼠标键键盘快捷方式（左 Alt+左 Shift+Num Lock）",
            "Keyboard shortcut for Mouse keys",
            "允许使用左 Alt + 左 Shift + Num Lock 开关鼠标键（SPI_SETMOUSEKEYS MKF_HOTKEYACTIVE）",
            Accessibility, "鼠标", "Mouse",
        )
        .pinyin("shubiaojian kuaijie jianpan", "sbjkj")
        .aliases(&["鼠标键快捷键", "MKF_HOTKEYACTIVE", "mouse keys shortcut"])
        .tags(&["accessibility", "mouse"])
        .uri("ms-settings:easeofaccess-mouse")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(false))
        .hint("SystemParametersInfoW(SPI_GET/SETMOUSEKEYS MKF_HOTKEYACTIVE 0x4)")
        .note("Native：通过 SPI_SETMOUSEKEYS 读写 MKF_HOTKEYACTIVE 位并回读。")
        .source_hint("SPI MOUSEKEYS MKF_HOTKEYACTIVE")
        .build(),

        ItemBuilder::new(
            "accessibility.sticky_keys_indicator",
            "在任务栏上显示粘滞键图标",
            "Show the Sticky keys icon on the taskbar",
            "启用粘滞键时在任务栏通知区域显示状态图标（SPI_SETSTICKYKEYS SKF_INDICATOR）",
            Accessibility, "键盘", "Keyboard",
        )
        .pinyin("renwulan xianshi zhanzhijian tubiao", "zzjtb")
        .aliases(&["粘滞键图标", "SKF_INDICATOR", "sticky keys icon"])
        .tags(&["accessibility", "keyboard"])
        .uri("ms-settings:easeofaccess-keyboard")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint("SystemParametersInfoW(SPI_GET/SETSTICKYKEYS SKF_INDICATOR 0x20)")
        .note("Native：通过 SPI_SETSTICKYKEYS 读写 SKF_INDICATOR 位并回读。")
        .source_hint("SPI STICKYKEYS SKF_INDICATOR")
        .build(),

        ItemBuilder::new(
            "accessibility.mouse_keys_indicator",
            "在任务栏上显示鼠标键图标",
            "Show the Mouse keys icon on the taskbar",
            "启用鼠标键时在任务栏通知区域显示状态图标（SPI_SETMOUSEKEYS MKF_INDICATOR）",
            Accessibility, "鼠标", "Mouse",
        )
        .pinyin("renwulan xianshi shubiaojian tubiao", "sbjtb")
        .aliases(&["鼠标键图标", "MKF_INDICATOR", "mouse keys icon"])
        .tags(&["accessibility", "mouse"])
        .uri("ms-settings:easeofaccess-mouse")
        .status(Native).risk(Low).perm(User).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint("SystemParametersInfoW(SPI_GET/SETMOUSEKEYS MKF_INDICATOR 0x20)")
        .note("Native：通过 SPI_SETMOUSEKEYS 读写 MKF_INDICATOR 位并回读。")
        .source_hint("SPI MOUSEKEYS MKF_INDICATOR")
        .build(),

        ItemBuilder::new(
            "system.remote_desktop_nla",
            "要求设备使用网络级别身份验证（NLA）进行远程桌面连接",
            "Require devices to use Network Level Authentication to connect (RDP)",
            "要求远程桌面连接在建立完整会话前完成 NLA 认证（RDP-Tcp\\UserAuthentication；需管理员）",
            System, "远程桌面", "Remote Desktop",
        )
        .pinyin("yuancheng zhuomian wangluo jibie shenfen yanzheng nla", "rdpnla")
        .aliases(&["NLA", "网络级别身份验证", "UserAuthentication", "RDP NLA"])
        .tags(&["system", "remote", "security"])
        .uri("ms-settings:remotedesktop")
        .status(Native).risk(High).perm(Admin).recoverable(true)
        .control(SettingControl::Toggle, SettingValue::Bool(true))
        .hint(r"HKLM\SYSTEM\CurrentControlSet\Control\Terminal Server\WinStations\RDP-Tcp\UserAuthentication")
        .note("Native（Admin）：写入 RDP-Tcp\\UserAuthentication（1=要求 NLA / 0=允许非 NLA）并回读。")
        .source_hint(r"RDP-Tcp\UserAuthentication")
        .build(),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_covers_all_categories_and_unique_ids() {
        let catalog = SettingsCatalog::new();
        assert!(catalog.all().len() >= 185, "expected Win11-structured comprehensive catalog");

        let mut ids = HashSet::new();
        for item in catalog.all() {
            assert!(ids.insert(&item.id), "duplicate setting id: {}", item.id);
            assert!(!item.title_zh.is_empty());
            assert!(!item.title_en.is_empty());
            assert!(!item.pinyin.is_empty(), "missing pinyin for {}", item.id);
            assert!(!item.pinyin_initials.is_empty(), "missing initials for {}", item.id);
            if item.status == ImplementationStatus::Uri {
                assert!(item.ms_settings_uri.is_some(), "URI item {} missing ms_settings_uri", item.id);
                assert!(
                    matches!(item.control, SettingControl::UriLink),
                    "URI item {} must use UriLink control",
                    item.id
                );
            }
            if matches!(item.control, SettingControl::UriLink) {
                assert_eq!(
                    item.status,
                    ImplementationStatus::Uri,
                    "UriLink control on {} must be status Uri",
                    item.id
                );
            }
        }

        let summaries = catalog.category_summaries();
        assert_eq!(summaries.len(), SettingCategory::all().len());
        for s in summaries {
            assert!(s.total_count > 0, "category {:?} has 0 items", s.category);
        }
    }

    #[test]
    fn upgraded_items_are_in_app_not_uri() {
        use ImplementationStatus::{AppPreference, Managed, Native, ReadOnly};
        let catalog = SettingsCatalog::new();
        let native_ids = [
            "personalization.wallpaper_uri",
            "personalization.lockscreen_uri",
            "personalization.colors_accent_uri",
            "system.display_scale",
            "system.environment_variables",
            "system.performance_options",
            "system.startup_recovery",
            "system.startup_recovery_dump",
            "devices.autoplay_uri",
            "privacy.for_developers_uri",
            "accessibility.high_contrast_uri",
            "accessibility.text_scale_uri",
            "time.date_time_uri",
            "system.multitasking_uri",
            "system.display_uri",
            "system.sound_uri",
            "privacy.location_uri",
            "privacy.camera_permission_uri",
            "privacy.microphone_uri",
            "privacy.find_my_device_uri",
            "gaming.captures_uri",
            "gaming.graphics_uri",
            "accessibility.narrator_uri",
            "accessibility.magnifier_uri",
            "devices.touchpad_uri",
            "devices.usb_uri",
            "time.typing_uri",
            "time.region_uri",
            "personalization.dynamic_lighting_uri",
            "personalization.start_uri",
            "network.firewall_uri",
            "system.projecting_uri",
        ];
        for id in native_ids {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, Native, "{} should be Native", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }
        let managed_ids = [            "system.disk_management",
            "system.system_restore",
            "system.sound_advanced",
            "system.sound_endpoints",
            "system.sound_volume_mixer",
            "system.display_topology",
            "devices.device_manager",
            "devices.printers_add_by_ip",
            "network.adapter_advanced",
            "apps.installed_apps_uri",
            "apps.default_apps_uri",
            "system.storage_spaces",
            "devices.bluetooth_uri",
            "devices.printers_uri",
            "network.wifi_uri",
            "network.vpn_uri",
            "update.windows_update_uri",
            "apps.optional_features",
            "privacy.windows_security_uri",
            "system.multiple_displays",
            "system.troubleshoot",
            "system.recovery_advanced_startup",
            "personalization.fonts_folder",
            "network.advanced_sharing",
            "privacy.search_windows",
            "update.optional_updates",
            "system.recovery_reset",
            "personalization.taskbar_corner_overflow",
            "apps.video_playback",
            "accounts.other_users",
            "network.metered_connection",
            "system.battery_saver",
            "network.ethernet_uri",
            "network.dialup_uri",
            "devices.connected_devices",
            "time.language_features",
            "system.computer_name",
            "apps.app_execution_aliases",
            "accessibility.keyboard_page",
            "system.user_profiles",
            "personalization.fonts_installed",
        ];
        for id in managed_ids {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, Managed, "{} should be Managed", id);
        }
        for id in [
            "personalization.taskbar_end_task",
            "personalization.taskbar_combine",
            "system.print_screen_snipping",
        ] {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, Native, "{} should be Native", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }
        let fonts_list = catalog.get("personalization.fonts_installed").unwrap();
        assert_eq!(fonts_list.status, Managed);
        assert!(
            fonts_list.description_zh.contains("名称") || fonts_list.notes_zh.as_deref().unwrap_or("").contains("名称"),
            "fonts_installed must describe in-app name listing, got desc={} notes={:?}",
            fonts_list.description_zh,
            fonts_list.notes_zh
        );
        assert!(
            fonts_list.notes_zh.as_deref().unwrap_or("").contains("后备")
                || fonts_list.registry_or_api_hint.contains("后备")
                || fonts_list.value_source_hint_zh.as_deref().unwrap_or("").to_ascii_lowercase().contains("fallback"),
            "fonts_installed must label folder open as fallback"
        );
        let start_folders = catalog.get("personalization.start_folders").unwrap();
        assert_eq!(start_folders.status, Native);
        assert!(!matches!(start_folders.control, SettingControl::UriLink));
        let bitlocker = catalog.get("privacy.device_encryption_uri").unwrap();
        assert_eq!(bitlocker.status, ReadOnly);
        let spaces = catalog.get("system.storage_spaces").unwrap();
        assert_eq!(spaces.status, Managed);
        let upgraded_from_uri = [
            "system.focus_assist",
            "system.focus_session_duration",
            "gaming.xbox_networking",
        ];
        for id in upgraded_from_uri {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, Managed, "{} should now be Managed in-app", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }
        let hotspot = catalog.get("network.mobile_hotspot").expect("network.mobile_hotspot");
        assert_eq!(hotspot.status, Managed, "mobile hotspot must be Managed WinRT toggle");
        assert!(matches!(hotspot.control, SettingControl::Toggle));
        assert!(catalog.get("network.mobile_hotspot_uri").is_none(), "old uri id must be removed");
        let night = catalog.get("system.display_night_light").unwrap();
        assert_eq!(night.status, Native, "night light CloudStore state toggle is Native");
        assert!(matches!(night.control, SettingControl::Toggle));
        let local_pref = catalog.get("accounts.local_account_path").unwrap();
        assert_eq!(local_pref.status, AppPreference, "local account emphasis must be AppPreference, not Native Windows");
        assert_ne!(local_pref.status, Native, "must not count as Native Windows setting");
        assert!(
            local_pref.title_zh.contains("界面偏好")
                || local_pref.notes_zh.as_deref().unwrap_or("").contains("应用偏好")
                || local_pref.notes_zh.as_deref().unwrap_or("").contains("APP_PREFERENCE"),
            "local account item must be labeled as Rudderset UI preference, not Windows policy"
        );
        assert!(
            local_pref.registry_or_api_hint.contains("Rudderset"),
            r"local account preference must point at Software\Rudderset, not claim MSA policy"
        );
        for id in [
            "accounts.family_uri",
            "accounts.email_accounts",
        ] {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, ReadOnly, "{} should be ReadOnly", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }
        let adaptive = catalog.get("system.display_brightness_adaptive").unwrap();
        assert_eq!(adaptive.status, Native, "sensor adaptive brightness should be Native");
        assert!(!matches!(adaptive.control, SettingControl::UriLink));
        assert!(
            adaptive.title_zh.contains("照明") || adaptive.title_en.to_lowercase().contains("lighting"),
            "sensor item must be labeled as lighting/sensor adaptive, got zh={} en={}",
            adaptive.title_zh,
            adaptive.title_en
        );
        assert!(
            !adaptive.title_zh.contains("内容") && !adaptive.title_en.to_lowercase().contains("content"),
            "sensor AdaptiveBrightness item must not use content-CABC title"
        );
        assert!(
            adaptive.registry_or_api_hint.contains("AdaptiveBrightness"),
            "sensor item must point at AdaptiveBrightness"
        );
        let content_cabc = catalog.get("system.display_brightness_content").unwrap();
        assert_eq!(
            content_cabc.status, ReadOnly,
            "content CABC must stay ReadOnly; writing AdaptiveBrightness must not make it Native"
        );
        assert!(
            content_cabc.title_zh.contains("内容")
                || content_cabc.title_en.to_lowercase().contains("content"),
            "content CABC item must keep content title"
        );
        assert!(
            matches!(content_cabc.control, SettingControl::ReadOnly),
            "content CABC must be ReadOnly control, not a Native toggle"
        );
        assert!(
            !matches!(content_cabc.control, SettingControl::Toggle),
            "content CABC must not be a Toggle merely because sensor adaptive brightness exists"
        );
        assert!(
            content_cabc
                .notes_zh
                .as_deref()
                .unwrap_or("")
                .contains("CABC")
                || content_cabc
                    .registry_or_api_hint
                    .to_lowercase()
                    .contains("featuretestcontrol"),
            "content item must document CABC/OEM probe, not claim sensor Native write"
        );
        for id in [
            "network.ethernet_uri",
            "network.dialup_uri",
            "devices.connected_devices",
            "time.language_features",
            "system.machine_environment_variables",
        ] {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, Managed, "{} should be Managed", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }
        let xbox = catalog.get("gaming.xbox_networking").unwrap();
        assert_eq!(xbox.status, Managed);
        assert!(!matches!(xbox.control, SettingControl::UriLink));
        for id in ["update.optional_updates", "system.recovery_reset"] {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, Managed, "{} should be Managed", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }
        
        for id in ["accessibility.voice_uri", "accessibility.eye_control"] {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, Managed, "{} should be Managed launch/probe", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }
        let readonly_now = [
            "accounts.signin_options_uri",
            "accounts.windows_backup_uri",
            "system.phone_link",
            "network.data_usage",
            "accounts.family_uri",
            "accounts.email_accounts",
            "apps.apps_for_websites_uri",
            "accounts.work_school_uri",
            "privacy.device_encryption_uri",
            "accounts.passkeys",
            "system.display_brightness_content",
            "accounts.linked_devices",
        ];
        for id in readonly_now {
            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, ReadOnly, "{} should be ReadOnly", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }
        for id in [
            "system.graphics_settings",
            "system.notifications_settings",
            "privacy.search_permissions",
            "privacy.search_web_results",
            "privacy.search_cloud_msa",
            "privacy.search_cloud_aad",
            "apps.advanced_app_settings",
            "privacy.presence_sensing",
            "personalization.explorer_launch_to",
            "personalization.touch_keyboard_auto",
            "personalization.color_prevalence_start",
            "personalization.color_prevalence_titlebars",
            "system.shake_minimize",
            "system.snap_layouts_flyout",
            "system.rotation_lock",
            "accounts.signin_info_restart",
            "system.storage_sense_schedule",
            "system.storage_sense_temp_files",
            "system.storage_sense_recycle_bin",
            "system.storage_sense_downloads",
            "devices.mouse_primary_button",
            "devices.keyboard_repeat_delay",
            "devices.keyboard_repeat_rate",
            "system.storage_sense_recycle_days",
            "system.storage_sense_downloads_days",
            "personalization.explorer_compact_mode",
            "personalization.start_show_most_used",
            "update.restart_notifications",
            "update.advanced_options_uri",
            "personalization.taskbar_autohide",
            "personalization.taskbar_badges",
            "personalization.taskbar_flashing",
            "personalization.desktop_icon_this_pc",
            "personalization.desktop_icon_user_files",
            "personalization.desktop_icon_network",
            "personalization.desktop_icon_recycle_bin",
            "personalization.desktop_icon_control_panel",
            "personalization.taskbar_show_desktop",
            "personalization.taskbar_all_displays",
            "personalization.taskbar_multi_monitor_mode",
            "personalization.explorer_item_checkboxes",
            "devices.mouse_double_click_speed",
            "devices.cursor_blink_rate",
            "system.snap_suggest",
            "system.snap_layouts_drag_top",
            "system.snap_joint_resize",
            "personalization.wallpaper_fit",
            "personalization.auto_accent_color",
            "system.notifications_sound",
            "system.virtual_desktop_taskbar",
            "system.virtual_desktop_alttab",
            "devices.mouse_pointer_trails",
            "devices.mouse_hide_while_typing",
            "devices.mouse_pointer_sonar",
            "system.battery_percentage",
            "apps.default_terminal",
            "personalization.explorer_show_recent",
            "personalization.explorer_show_frequent",
            "personalization.explorer_show_office_files",
            "personalization.explorer_separate_process",
            "personalization.explorer_restore_folders",
            "personalization.explorer_icons_only",
            "personalization.explorer_thumbnail_icon",
            "personalization.explorer_hide_empty_drives",
            "personalization.explorer_sharing_wizard",
            "personalization.explorer_sync_provider_notifications",
            "personalization.explorer_show_drive_letters",
            "personalization.explorer_folder_size_tip",
            "personalization.explorer_nav_expand_to_current",
            "personalization.explorer_hide_protected_os",
            "accessibility.underline_shortcuts",
            "time.time_zone",
            "time.auto_dst",
            "system.power_screen_timeout_battery",
            "system.power_sleep_timeout_battery",
            "devices.touchpad_tap",
            "devices.touchpad_reverse_scrolling",
            "devices.touchpad_two_finger_tap",
            "devices.touchpad_tap_and_drag",
            "devices.touchpad_two_finger_scroll",
            "devices.touchpad_pinch_zoom",
            "devices.touchpad_right_click_zone",
            "personalization.explorer_show_info_tip",
            "personalization.explorer_nav_show_all_folders",
            "personalization.explorer_nav_show_libraries",
            "gaming.capture_audio",
            "accessibility.audio_description",
            "personalization.explorer_full_path_title",
            "personalization.explorer_show_comp_color",
            "personalization.taskbar_desktop_peek",
            "devices.mouse_scroll_inactive_windows",
            "devices.numlock_on_startup",
            "system.windows_welcome_experience",
            "system.recycle_confirm_delete",
            "system.power_hibernate_timeout",
            "system.power_hibernate_timeout_battery",
            "system.power_disk_timeout",
            "system.power_disk_timeout_battery",
            "system.tips_and_suggestions",
            "system.setup_suggestions",
            "privacy.silent_app_install",
            "personalization.taskbar_chat",
            "accessibility.filter_keys_hotkey",
            "accessibility.filter_keys_sound",
            "accessibility.filter_keys_mode",
            "accessibility.filter_keys_time_ms",
            "accessibility.sticky_keys_hotkey",
            "accessibility.sticky_keys_sound",
            "accessibility.toggle_keys_hotkey",
            "accessibility.mouse_keys_max_speed",
            "accessibility.mouse_keys_accel",
            "devices.mouse_pointer_scheme",
            "system.graphics_auto_hdr",
            "system.graphics_windowed_optimizations",
            "system.graphics_vrr",
            "accessibility.color_filter_type",
            "accessibility.color_filter_hotkey",
            "accessibility.magnifier_zoom",
            "accessibility.magnifier_follow_mouse",
            "accessibility.magnifier_follow_focus",
            "accessibility.magnifier_follow_caret",
            "accessibility.magnifier_follow_narrator",
            "accessibility.narrator_speech_speed",
            "accessibility.narrator_speech_pitch",
            "accessibility.narrator_speech_volume",
            "accessibility.live_captions_audio",
            "devices.pen_app_suggestions",
            "devices.touchpad_uri",
            "accessibility.captions",
            "devices.touchpad_cursor_speed",
            "devices.touchpad_sensitivity",
            "devices.touchpad_three_finger_tap",
            "devices.touchpad_four_finger_tap",
            "devices.touchpad_three_finger_swipe",
            "devices.touchpad_four_finger_swipe",
            "personalization.background_type",
            "personalization.background_slideshow_interval",
            "personalization.start_show_recently_added",
            "accessibility.magnifier_view_mode",
            "personalization.start_show_most_used",
            "personalization.start_show_recent_section",
            "system.notifications_settings",
            "system.notifications_lock_critical",
            "personalization.background_slideshow_shuffle",
            "personalization.background_solid_color",
            "accessibility.live_captions_profanity_filter",
            "accessibility.caption_style",
            "devices.pen_as_mouse",
            "accessibility.visual_alerts",
            "system.notification_duration",
            "accessibility.narrator_autostart",
            "accessibility.narrator_keyboard_shortcut",
            "system.clipboard_suggested_actions",
            "privacy.search_highlights",
            "accessibility.text_cursor_thickness",
            "devices.mouse_horizontal_scroll",
            "personalization.taskbar_touch_keyboard_icon",
            "gaming.capture_video_fps",
            "gaming.capture_video_quality",
            "gaming.capture_mouse_cursor",
            "gaming.capture_max_duration",
            "accessibility.text_cursor_indicator_size",
            "devices.mouse_snap_to_default_button",
            "time.typing_multilingual_suggestions",
            "time.typing_space_after_suggestion",
            "update.get_latest_updates_asap",
            "update.metered_download",
            "accessibility.magnifier_invert_colors",
            "accessibility.magnifier_smooth_edges",
            "accessibility.narrator_verbosity",
            "privacy.app_launch_tracking",
            "privacy.language_list_access",
            "devices.let_windows_manage_default_printer",
            "time.first_day_of_week",
            "time.short_time_format",
            "time.short_date_format",
            "time.measurement_system",
            "accessibility.magnifier_increment",
            "system.remote_assistance",
            "network.proxy_bypass_local",
            "system.power_button_action",
            "system.power_button_action_battery",
            "system.sleep_button_action",
            "system.sleep_button_action_battery",
            "time.long_time_format",
            "time.long_date_format",
            "accessibility.sticky_keys_lock_twice",
            "accessibility.sticky_keys_turn_off_two_keys",
            "accessibility.mouse_keys_ctrl_shift",
            "accessibility.mouse_keys_numlock_mode",
            "personalization.desktop_show_icons",
            "network.proxy_pac_url",
            "personalization.explorer_show_status_bar",
            "personalization.explorer_auto_type_behavior",
            "accessibility.high_contrast_hotkey",
            "accessibility.mouse_keys_hotkey",
            "accessibility.sticky_keys_indicator",
            "accessibility.mouse_keys_indicator",
            "system.remote_desktop_nla",
        ] {

            let item = catalog.get(id).expect(id);
            assert_eq!(item.status, Native, "{} should be Native", id);
            assert!(!matches!(item.control, SettingControl::UriLink), "{} must not be UriLink", id);
        }

        let default_apps = catalog.get("apps.default_apps_uri").unwrap();
        assert_eq!(default_apps.status, Managed, "default apps should be Managed read-only associations");
        assert!(!matches!(default_apps.control, SettingControl::UriLink));
        let summaries = catalog.category_summaries();
        let totals = summaries.iter().fold((0, 0, 0, 0, 0, 0, 0), |acc, s| {
            (
                acc.0 + s.native_count,
                acc.1 + s.managed_count,
                acc.2 + s.uri_count,
                acc.3 + s.read_only_count,
                acc.4 + s.planned_count,
                acc.5 + s.unsupported_count,
                acc.6 + s.app_preference_count,
            )
        });
        assert_eq!(totals.2, 0, "expected 0 URI remainders now that focus assist, focus sessions, and xbox networking are Managed in-app, got {}", totals.2);
        assert_eq!(totals.4, 0, "storage spaces should no longer be Planned");
        assert_eq!(totals.6, 1, "exactly one AppPreference (local account emphasis), got {}", totals.6);
        assert_eq!(
            totals.0 + totals.1 + totals.2 + totals.3 + totals.4 + totals.5 + totals.6,
            catalog.all().len(),
            "status counts must cover whole catalog"
        );
    }
}
