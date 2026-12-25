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
