import { describe, expect, it } from "vitest";
import { formatSettingValue } from "../types";

describe("formatSettingValue", () => {
  it("formats boolean, int, string and none values cleanly", () => {
    expect(formatSettingValue({ type: "bool", value: true })).toBe("开启");
    expect(formatSettingValue({ type: "bool", value: false })).toBe("关闭");
    expect(formatSettingValue({ type: "int", value: 12 })).toBe("12");
    expect(formatSettingValue({ type: "string", value: "center" })).toBe("center");
    expect(formatSettingValue({ type: "none" })).toBe("未设置");
  });

  it("maps select wire values to human labels", () => {
    expect(formatSettingValue({ type: "string", value: "windows_and_tabs" })).toBe("窗口和标签页");
    expect(formatSettingValue({ type: "string", value: "sleep" })).toBe("睡眠");
    expect(formatSettingValue({ type: "string", value: "medium" })).toBe("中");
  });

  it("summarizes cabc and power_timeout payloads", () => {
    expect(formatSettingValue({ type: "string", value: "cabc: ambient=unknown feature_test_adapters=0 ; note=x" })).toContain("内容自适应亮度由显示驱动决定");
    expect(formatSettingValue({ type: "string", value: "power_timeout: kind=sleep ac_minutes=(unparsed)" })).toContain("睡眠");
  });
});

import { formatCurrentValueFor } from "../types";
import { subcategoryIconKey } from "../categoryNav";
import fixture from "./fixtures/settings.json";

describe("formatCurrentValueFor", () => {
  const rows = fixture as unknown as Array<{ item: { id: string; category: string; subcategory_zh: string; control: never } }>;
  const item = (id: string) => rows.find((r) => r.item.id === id)!.item as never;

  it("never shows the cabc probe token", () => {
    const label = formatCurrentValueFor(item("system.display_brightness_content"), { type: "string", value: "cabc_probe" });
    expect(label).toContain("内容自适应亮度由显示驱动决定");
    expect(label).not.toContain("cabc_probe");
    expect(formatSettingValue({ type: "string", value: "cabc_probe" })).not.toContain("cabc_probe");
  });

  it("labels power modes", () => {
    expect(formatCurrentValueFor(item("system.power_plan"), { type: "string", value: "balanced" })).toBe("平衡");
    expect(formatCurrentValueFor(item("system.power_plan"), { type: "string", value: "power_saver" })).toBe("节能");
    expect(formatCurrentValueFor(item("system.power_plan"), { type: "string", value: "high_performance" })).toBe("高性能");
  });

  it("shows never and minutes for timeouts", () => {
    expect(formatCurrentValueFor(item("system.power_hibernate_timeout"), { type: "string", value: "0" })).toBe("从不");
    expect(formatCurrentValueFor(item("system.power_hibernate_timeout"), { type: "string", value: "120" })).toBe("2 小时");
    expect(formatCurrentValueFor(item("system.power_sleep_timeout"), { type: "string", value: "30" })).toBe("30 分钟");
  });
});

describe("subcategory icons", () => {
  it("gives Windows Update subcategories distinct icons", () => {
    const names = ["高级选项", "传递优化", "Windows 更新", "其他选项", "更新历史记录", "Windows 预览体验计划"];
    const keys = names.map((n) => subcategoryIconKey("windows_update", n));
    expect(new Set(keys).size).toBe(names.length);
    expect(keys).not.toContain("windows_update");
  });
});
