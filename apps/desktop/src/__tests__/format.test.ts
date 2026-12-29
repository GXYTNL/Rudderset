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
    expect(formatSettingValue({ type: "string", value: "cabc: ambient=unknown feature_test_adapters=0 ; note=x" })).toContain("环境光自适应");
    expect(formatSettingValue({ type: "string", value: "power_timeout: kind=sleep ac_minutes=(unparsed)" })).toContain("睡眠");
  });
});
