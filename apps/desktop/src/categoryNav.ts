import type { SettingDetail } from "./types";
import { groupSettingsBySubcategory } from "./uiPrefs";

export interface SubcategoryCard {
  name: string;
  items: SettingDetail[];
  examples: string[];
}

export interface Level3Group {
  key: string;
  title: string;
  items: SettingDetail[];
}

/** Level-2 hub cards, in catalog order. */
export function buildSubcategoryCards(settings: SettingDetail[]): SubcategoryCard[] {
  return groupSettingsBySubcategory(settings).map(([name, items]) => ({
    name,
    items,
    examples: items.slice(0, 3).map((d) => d.item.title_zh),
  }));
}

interface SectionRule {
  title: string;
  subcategories: string[];
  re: RegExp;
}

const SECTION_RULES: SectionRule[] = [
  // File Explorer (文件资源管理器)
  { title: "快速访问", subcategories: ["文件资源管理器"], re: /快速访问|show_recent|show_frequent|office_files/i },
  { title: "导航窗格", subcategories: ["文件资源管理器"], re: /导航窗格|nav_/i },
  { title: "文件和文件夹显示", subcategories: ["文件资源管理器"], re: /扩展名|隐藏|缩略图|复选框|状态栏|图标|完整路径|颜色显示|弹出说明|大小信息|经典右键|紧凑|打开位置|单独的进程|还原上一个|空驱动器|共享向导|同步提供程序|驱动器号|键入时/ },

  // Power & battery (电源和电池)
  { title: "屏幕、睡眠与休眠", subcategories: ["电源和电池"], re: /关闭屏幕|睡眠时间|休眠时间|关闭硬盘/ },
  { title: "电源和睡眠按钮", subcategories: ["电源和电池"], re: /按钮的操作|合盖/ },
  { title: "电池", subcategories: ["电源和电池"], re: /电池|节能/ },
  { title: "电源模式与计划", subcategories: ["电源和电池"], re: /电源性能|电源计划|快速启动/ },

  // Taskbar (任务栏)
  { title: "任务栏按钮", subcategories: ["任务栏"], re: /小组件|任务视图|搜索框|聊天按钮|结束任务/ },
  { title: "任务栏行为", subcategories: ["任务栏"], re: /对齐|合并任务栏|自动隐藏|徽章|闪烁/ },
  { title: "系统托盘与多显示器", subcategories: ["任务栏"], re: /显示器|托盘|角落|Peek|触控键盘|溢出|图标/ },

  // Touchpad (触摸板)
  { title: "轻击与点击", subcategories: ["触摸板"], re: /轻击|点按|右下角/ },
  { title: "滚动与缩放", subcategories: ["触摸板"], re: /滚动|捏合|光标速度|灵敏度/ },
  { title: "手势", subcategories: ["触摸板"], re: /三指|四指|滑动/ },

  // Keyboard (键盘)
  { title: "粘滞键", subcategories: ["键盘"], re: /粘滞/ },
  { title: "筛选键", subcategories: ["键盘"], re: /筛选/ },
  { title: "键盘行为", subcategories: ["键盘"], re: /切换键|下划线|Num Lock|重复|光标闪烁|辅助功能键盘|Print Screen|截图/i },

  // Display (显示)
  { title: "亮度与夜间模式", subcategories: ["显示"], re: /亮度|夜间/ },
  { title: "缩放、分辨率与多显示器", subcategories: ["显示"], re: /缩放|分辨率|显示器|投影|旋转|HDR/ },
  { title: "图形", subcategories: ["显示"], re: /图形|刷新率|窗口化|GPU|硬件加速/i },

  // App permissions (应用权限)
  { title: "设备访问权限", subcategories: ["应用权限"], re: /位置|相机|麦克风|无线电|状态感知|人体存在/ },
  { title: "个人信息权限", subcategories: ["应用权限"], re: /联系人|日历|通话|电子邮件|任务|消息|账户信息/ },
  { title: "文件库与诊断权限", subcategories: ["应用权限"], re: /文档|图片|视频|文件系统|屏幕截图|应用诊断/ },

  // Accessibility Vision
  { title: "放大镜", subcategories: ["放大镜", "视觉"], re: /放大镜/ },
  { title: "颜色滤镜", subcategories: ["颜色滤镜", "视觉"], re: /颜色滤镜/ },
];

function haystack(detail: SettingDetail): string {
  return detail.item.id + " " + detail.item.title_zh + " " + detail.item.tags.join(" ");
}

/**
 * Split a large subcategory into Level-3 expander groups.
 * Rules are scoped by subcategory_zh to prevent cross-subcategory regex collisions.
 * Returns a single untitled group when the list is short or has no useful split.
 */
export function groupLevel3Sections(items: SettingDetail[]): Level3Group[] {
  if (items.length <= 6) {
    return [{ key: "all", title: "", items }];
  }
  const buckets = new Map<string, SettingDetail[]>();
  const other: SettingDetail[] = [];
  for (const detail of items) {
    const sub = detail.item.subcategory_zh || "";
    const text = haystack(detail);
    const rule = SECTION_RULES.find(
      (r) => r.subcategories.includes(sub) && r.re.test(text)
    );
    if (!rule) {
      other.push(detail);
      continue;
    }
    const list = buckets.get(rule.title) ?? [];
    list.push(detail);
    buckets.set(rule.title, list);
  }
  const groups: Level3Group[] = [];
  for (const rule of SECTION_RULES) {
    const list = buckets.get(rule.title);
    if (list && list.length > 0) {
      groups.push({ key: rule.title, title: rule.title, items: list });
    }
  }
  if (other.length > 0) {
    groups.push({ key: "其他", title: "其他", items: other });
  }
  if (groups.length < 2) {
    return [{ key: "all", title: "", items }];
  }
  return groups;
}

export function findSubcategoryForSetting(
  settings: SettingDetail[],
  settingId: string
): string | null {
  const hit = settings.find((d) => d.item.id === settingId);
  if (!hit) return null;
  return hit.item.subcategory_zh || "其他";
}

export function sectionKeyForSetting(items: SettingDetail[], settingId: string): string | null {
  const groups = groupLevel3Sections(items);
  const hit = groups.find((g) => g.items.some((d) => d.item.id === settingId));
  return hit ? hit.key : null;
}

/** Short human blurb for System (and shared) subcategory hub cards. */
export function subcategoryBlurb(name: string): string {
  const map: Record<string, string> = {
    "显示": "亮度、缩放、夜间模式与多显示器",
    "声音": "输出设备、音量与空间音效",
    "通知": "横幅、勿扰与应用通知",
    "专注": "专注时段与勿扰联动",
    "电源和电池": "屏幕、睡眠、电源按钮与电池",
    "存储": "存储感知、磁盘与临时文件",
    "多任务处理": "贴靠布局、桌面与切换",
    "激活": "Windows 激活状态",
    "疑难解答": "常用诊断与修复入口",
    "恢复": "重置、启动设置与恢复选项",
    "投影到此电脑": "无线投影接收",
    "远程桌面": "远程桌面开关与相关选项",
    "剪贴板": "云剪贴板与历史记录",
    "附近共享": "附近共享开关",
    "开发者选项": "开发人员功能",
    "系统信息": "设备名称、硬件与 Windows 规格",
    "关于": "设备名称、硬件与 Windows 规格",
    "关于 / 高级系统设置": "高级系统属性与相关入口",
    "启动": "登录时自动启动的应用",
    "已安装的应用": "已安装应用列表与卸载",
    "默认应用": "按文件类型与协议的默认应用",
    "可选功能": "可选 Windows 功能",
    "高级应用设置": "应用执行别名与终端等",
    "离线地图": "离线地图下载与存储",
    "视频播放": "HDR 视频与播放选项",
  };
  return map[name] || "";
}

/** Icon key for subcategory hub cards (mapped in Icons.tsx). */
export function subcategoryIconKey(category: string, name: string): string {
  const map: Record<string, string> = {
    "显示": "display",
    "声音": "sound",
    "通知": "notification",
    "专注": "focus",
    "电源和电池": "power",
    "存储": "storage",
    "多任务处理": "multitask",
    "激活": "activation",
    "疑难解答": "troubleshoot",
    "恢复": "recovery",
    "投影到此电脑": "project",
    "远程桌面": "remote",
    "剪贴板": "clipboard",
    "附近共享": "share",
    "开发者选项": "developer",
    "系统信息": "about",
    "关于": "about",
    "关于 / 高级系统设置": "about",
    "启动": "startup",
    "已安装的应用": "apps",
    "默认应用": "defaults",
    "可选功能": "optional",
    "高级应用设置": "advanced",
    "离线地图": "maps",
    "视频播放": "video",
  };
  return map[name] || category;
}
