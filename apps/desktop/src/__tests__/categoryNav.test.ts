import { describe, expect, it } from "vitest";
import { buildSubcategoryCards, findSubcategoryForSetting, groupLevel3Sections } from "../categoryNav";
import type { SettingDetail } from "../types";

function detail(id: string, title: string, sub: string): SettingDetail {
  return {
    item: {
      id,
      title_zh: title,
      title_en: title,
      description_zh: "",
      category: "personalization",
      subcategory_zh: sub,
      subcategory_en: sub,
      pinyin: "",
      pinyin_initials: "",
      aliases: [],
      tags: [],
      ms_settings_uri: null,
      status: "native",
      risk_level: "low",
      permission_scope: "user",
      recoverable: true,
      advanced_only: false,
      control: { type: "toggle" },
      default_value: { type: "bool", value: false },
      registry_or_api_hint: "",
      notes_zh: null,
    },
    current_value: { type: "bool", value: false },
    provider_mode: "sandbox_simulation",
    is_favorite: false,
    last_modified: null,
  } as unknown as SettingDetail;
}

describe("category navigation", () => {
  const explorer = [
    detail("personalization.show_file_extensions", "显示文件扩展名", "文件资源管理器"),
    detail("personalization.show_hidden_files", "显示隐藏的文件和文件夹", "文件资源管理器"),
    detail("personalization.explorer_show_recent", "快速访问显示最近使用的文件", "文件资源管理器"),
    detail("personalization.explorer_show_frequent", "快速访问显示常用文件夹", "文件资源管理器"),
    detail("personalization.explorer_nav_show_libraries", "在导航窗格中显示库", "文件资源管理器"),
    detail("personalization.explorer_nav_show_all_folders", "在导航窗格中显示所有文件夹", "文件资源管理器"),
    detail("personalization.explorer_status", "资源管理器显示状态栏", "文件资源管理器"),
    detail("personalization.colors", "应用深色模式", "颜色"),
  ];

  it("builds level-2 cards with examples", () => {
    const cards = buildSubcategoryCards(explorer);
    expect(cards.map((c) => c.name)).toEqual(["文件资源管理器", "颜色"]);
    expect(cards[0].examples.length).toBe(3);
    expect(cards[0].items).toHaveLength(7);
  });

  it("finds the subcategory for a deep-linked setting", () => {
    expect(findSubcategoryForSetting(explorer, "personalization.colors")).toBe("颜色");
    expect(findSubcategoryForSetting(explorer, "missing")).toBeNull();
  });

  it("splits a large subcategory into level-3 sections", () => {
    const groups = groupLevel3Sections(explorer.filter((d) => d.item.subcategory_zh === "文件资源管理器"));
    expect(groups.length).toBeGreaterThan(1);
    expect(groups.some((g) => g.title === "快速访问")).toBe(true);
    expect(groups.some((g) => g.title === "导航窗格")).toBe(true);
  });

  it("keeps short subcategories as one list", () => {
    const groups = groupLevel3Sections(explorer.filter((d) => d.item.subcategory_zh === "颜色"));
    expect(groups).toHaveLength(1);
    expect(groups[0].title).toBe("");
  });
});

describe("subcategory-scoped Level-3 grouping (regression)", () => {
  const makeDetail = (id: string, title_zh: string, subcategory_zh: string) =>
    ({
      item: {
        id,
        title_zh,
        title_en: id,
        description_zh: "",
        category: "personalization",
        subcategory_zh,
        subcategory_en: subcategory_zh,
        aliases: [],
        pinyin: "",
        pinyin_initials: "",
        tags: [],
        implementation_status: "NATIVE",
        risk_level: "LOW",
        permission_level: "USER",
        recoverable: true,
        requires_confirmation: false,
        advanced_only: false,
        control: { type: "toggle" },
        default_value: { type: "bool", value: false },
        registry_or_api_hint: "",
      },
      current_value: { type: "bool", value: false },
      is_favorite: false,
    }) as any;

  it("never mis-groups taskbar or display items across subcategories", () => {
    const taskbarItems = [
      makeDetail("personalization.taskbar_autohide", "自动隐藏任务栏", "任务栏"),
      makeDetail("personalization.taskbar_widgets", "小组件按钮", "任务栏"),
      makeDetail("personalization.taskbar_corner_overflow", "任务栏角落图标溢出", "任务栏"),
      makeDetail("personalization.taskbar_align", "任务栏对齐方式", "任务栏"),
      makeDetail("personalization.taskbar_search", "任务栏搜索框", "任务栏"),
      makeDetail("personalization.taskbar_badges", "任务栏徽章显示", "任务栏"),
      makeDetail("personalization.taskbar_multimon", "在所有显示器上显示任务栏", "任务栏"),
    ];
    const tbGroups = groupLevel3Sections(taskbarItems);
    expect(tbGroups.map((g) => g.title)).not.toContain("文件和文件夹显示");
    expect(tbGroups.map((g) => g.title)).toContain("任务栏行为");

    const displayItems = [
      makeDetail("system.display_brightness", "屏幕亮度", "显示"),
      makeDetail("system.display_night_light", "夜间模式", "显示"),
      makeDetail("system.multiple_displays", "多显示器投影模式", "显示"),
      makeDetail("system.display_topology", "显示器排列拓扑", "显示"),
      makeDetail("system.display_scale", "屏幕缩放", "显示"),
      makeDetail("system.display_hdr", "HDR 显示", "显示"),
      makeDetail("gaming.hw_gpu_scheduling", "硬件加速 GPU 计划（图形）", "显示"),
    ];
    const dispGroups = groupLevel3Sections(displayItems);
    expect(dispGroups.map((g) => g.title)).not.toContain("系统托盘与多显示器");
    expect(dispGroups.map((g) => g.title)).toContain("缩放、分辨率与多显示器");
    expect(dispGroups.map((g) => g.title)).toContain("图形");
  });
});
