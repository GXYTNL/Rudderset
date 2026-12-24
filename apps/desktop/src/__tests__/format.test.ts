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
});
