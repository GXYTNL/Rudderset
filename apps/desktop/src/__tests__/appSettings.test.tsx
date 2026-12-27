import { describe, expect, it } from "vitest";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { AppSettings } from "../pages/AppSettings";
import { CloseConfirmDialog } from "../components/CloseConfirmDialog";
import {
  compareVersions,
  DEFAULT_APP_PREFS,
  loadCloseBehavior,
  loadFontFamily,
  loadFontScale,
  loadLanguage,
  resetAppPreferences,
  resolveFontStack,
  saveCloseBehavior,
  saveFontFamily,
  saveFontScale,
  saveLanguage,
  type StorageLike,
} from "../uiPrefs";

function memStorage(): StorageLike {
  const map = new Map<string, string>();
  return {
    getItem: (k) => map.get(k) ?? null,
    setItem: (k, v) => {
      map.set(k, v);
    },
  };
}

describe("app settings preferences persistence", () => {
  it("persists and validates closeBehavior with ask default", () => {
    const s = memStorage();
    expect(loadCloseBehavior(s)).toBe("ask");
    saveCloseBehavior("tray", s);
    expect(loadCloseBehavior(s)).toBe("tray");
    saveCloseBehavior("exit", s);
    expect(loadCloseBehavior(s)).toBe("exit");
    s.setItem("rudderset.closeBehavior", "invalid");
    expect(loadCloseBehavior(s)).toBe("ask");
  });

  it("persists fontFamily and fontScale with safe defaults", () => {
    const s = memStorage();
    expect(loadFontFamily(s)).toBe("system");
    expect(loadFontScale(s)).toBe(100);

    saveFontFamily("mono", s);
    expect(loadFontFamily(s)).toBe("mono");
    expect(resolveFontStack("mono")).toContain("monospace");

    saveFontScale(110, s);
    expect(loadFontScale(s)).toBe(110);

    s.setItem("rudderset.fontScale", "250");
    expect(loadFontScale(s)).toBe(100);
  });

  it("persists language preference and resets all app preferences cleanly", () => {
    const s = memStorage();
    expect(loadLanguage(s)).toBe("zh-CN");
    saveLanguage("en-US", s);
    expect(loadLanguage(s)).toBe("en-US");

    saveCloseBehavior("tray", s);
    saveFontFamily("yahei", s);
    saveFontScale(120, s);

    const restored = resetAppPreferences(s);
    expect(restored).toEqual(DEFAULT_APP_PREFS);
    expect(loadCloseBehavior(s)).toBe("ask");
    expect(loadFontFamily(s)).toBe("system");
    expect(loadFontScale(s)).toBe(100);
    expect(loadLanguage(s)).toBe("zh-CN");
  });

  it("compares semantic versions accurately for update checks", () => {
    expect(compareVersions("0.1.0", "v0.1.0")).toBe(0);
    expect(compareVersions("0.1.0", "v0.1.1")).toBe(-1);
    expect(compareVersions("0.1.0", "v0.2.0")).toBe(-1);
    expect(compareVersions("1.0.0", "v0.9.9")).toBe(1);
    expect(compareVersions("0.1.0", "0.1.0-beta.1")).toBe(0);
  });
});

describe("AppSettings & CloseConfirmDialog render smoke", () => {
  const noop = () => {};

  it("renders AppSettings in Simplified Chinese with all 4 sections", () => {
    const html = renderToStaticMarkup(
      <AppSettings
        themePref="dark"
        accent="blue"
        material="soft-glass"
        density="standard"
        closeBehavior="ask"
        fontFamily="system"
        fontScale={100}
        language="zh-CN"
        onChangeTheme={noop}
        onChangeAccent={noop}
        onChangeMaterial={noop}
        onChangeDensity={noop}
        onChangeCloseBehavior={noop}
        onChangeFontFamily={noop}
        onChangeFontScale={noop}
        onChangeLanguage={noop}
        onOpenWizard={noop}
        onResetPreferences={noop}
        onPreviewCloseDialog={noop}
      />
    );
    expect(html).toContain("常规与窗口行为");
    expect(html).toContain("外观与字体");
    expect(html).toContain("语言");
    expect(html).toContain("关于与更新");
    expect(html).toContain("检查更新");
    expect(html).toContain("v0.1.2");
  });

  it("renders AppSettings in English with honest catalog note", () => {
    const html = renderToStaticMarkup(
      <AppSettings
        themePref="light"
        accent="emerald"
        material="frosted"
        density="compact"
        closeBehavior="tray"
        fontFamily="sans"
        fontScale={110}
        language="en-US"
        onChangeTheme={noop}
        onChangeAccent={noop}
        onChangeMaterial={noop}
        onChangeDensity={noop}
        onChangeCloseBehavior={noop}
        onChangeFontFamily={noop}
        onChangeFontScale={noop}
        onChangeLanguage={noop}
        onOpenWizard={noop}
        onResetPreferences={noop}
        onPreviewCloseDialog={noop}
      />
    );
    expect(html).toContain("General &amp; Window Behavior");
    expect(html).toContain("Appearance &amp; Typography");
    expect(html).toContain("Check for Updates");
    expect(html).toContain("Simplified Chinese");
  });

  it("renders CloseConfirmDialog in both zh-CN and en-US", () => {
    const zh = renderToStaticMarkup(
      <CloseConfirmDialog
        language="zh-CN"
        onMinimizeToTray={noop}
        onQuitApp={noop}
        onCancel={noop}
      />
    );
    expect(zh).toContain("关闭主窗口时如何处理？");
    expect(zh).toContain("最小化到系统托盘（后台运行）");
    expect(zh).toContain("彻底退出 Rudderset");
    expect(zh).toContain("记住我的选择");

    const en = renderToStaticMarkup(
      <CloseConfirmDialog
        language="en-US"
        onMinimizeToTray={noop}
        onQuitApp={noop}
        onCancel={noop}
      />
    );
    expect(en).toContain("When closing the main window");
    expect(en).toContain("Minimize to System Tray");
    expect(en).toContain("Quit Rudderset Completely");
  });
});
