import { describe, expect, it } from "vitest";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { APP_VERSION, AppSettings, currentVersionMessage } from "../pages/AppSettings";
import { getStrings } from "../i18n";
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
    expect(html).toContain("v0.1.8");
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
    expect(html).toContain("switches to English");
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

describe("Rudderset self-update helpers", () => {
  it("picks the Setup exe asset for the release tag", async () => {
    const { pickSetupAsset } = await import("../pages/AppSettings");
    const assets = [
      {
        name: "Rudderset-0.1.8-portable-win-x64.zip",
        browser_download_url:
          "https://github.com/GXYTNL/Rudderset/releases/download/v0.1.8/Rudderset-0.1.8-portable-win-x64.zip",
      },
      {
        name: "Rudderset-Setup-0.1.8.exe",
        browser_download_url:
          "https://github.com/GXYTNL/Rudderset/releases/download/v0.1.8/Rudderset-Setup-0.1.8.exe",
        size: 5477819,
      },
    ];
    expect(pickSetupAsset(assets, "v0.1.8")).toEqual({
      name: "Rudderset-Setup-0.1.8.exe",
      url: "https://github.com/GXYTNL/Rudderset/releases/download/v0.1.8/Rudderset-Setup-0.1.8.exe",
      size: 5477819,
    });
  });

  it("rejects assets from other hosts and missing assets", async () => {
    const { pickSetupAsset } = await import("../pages/AppSettings");
    expect(pickSetupAsset(undefined, "v0.1.8")).toBeNull();
    expect(
      pickSetupAsset(
        [
          {
            name: "Rudderset-Setup-0.1.8.exe",
            browser_download_url: "https://example.com/Rudderset-Setup-0.1.8.exe",
          },
        ],
        "v0.1.8",
      ),
    ).toBeNull();
  });

  it("compares multi-digit and newer local versions correctly", () => {
    expect(compareVersions("0.1.9", "v0.1.10")).toBe(-1);
    expect(compareVersions("0.1.10", "v0.1.9")).toBe(1);
    expect(compareVersions("0.2.0", "v0.1.9")).toBe(1);
    expect(compareVersions("0.1.6", "0.1.6")).toBe(0);
    expect(compareVersions("1.0", "v1.0.0")).toBe(0);
  });

  it("keeps APP_VERSION in sync with nsi, tauri and cargo versions", async () => {
    const { APP_VERSION } = await import("../pages/AppSettings");
    // Minimal node typings: the frontend tsconfig does not include @types/node.
    const fs = (await import(/* @vite-ignore */ "node:fs" as string)) as {
      readFileSync: (p: string, enc: string) => string;
    };
    const here = decodeURIComponent(new URL(".", import.meta.url).pathname);
    const root = here.replace(/apps\/desktop\/src\/__tests__\/$/, "");
    const nsi = fs.readFileSync(root + "portable-win/rudderset.nsi", "utf8");
    const tauri = JSON.parse(fs.readFileSync(root + "src-tauri/tauri.conf.json", "utf8")) as { version: string };
    const cargo = fs.readFileSync(root + "Cargo.toml", "utf8");
    const desktopCargo = fs.readFileSync(root + "src-tauri/Cargo.toml", "utf8");
    const pkg = JSON.parse(fs.readFileSync(root + "apps/desktop/package.json", "utf8")) as { version: string };
    const nsiVersion = /!define APP_VERSION "([^"]+)"/.exec(nsi)?.[1];
    const cargoVersion = /\[workspace\.package\][^[]*?version\s*=\s*"([^"]+)"/s.exec(cargo)?.[1];
    const desktopCargoVersion = /^version\s*=\s*"([^"]+)"/m.exec(desktopCargo)?.[1];
    expect(nsiVersion).toBe(APP_VERSION);
    expect(tauri.version).toBe(APP_VERSION);
    expect(cargoVersion).toBe(APP_VERSION);
    expect(desktopCargoVersion).toBe(APP_VERSION);
    expect(pkg.version).toBe(APP_VERSION);

    expect(nsi).toContain('VIProductVersion "${APP_VERSION}.0"');
    expect(nsi).toContain('VIFileVersion "${APP_VERSION}.0"');
    expect(nsi).toContain('VIAddVersionKey /LANG=2052 "FileVersion" "${APP_VERSION}.0"');
    expect(nsi).toContain('VIAddVersionKey /LANG=2052 "ProductVersion" "${APP_VERSION}"');
    for (const key of ["ProductName", "FileDescription", "InternalName", "OriginalFilename", "CompanyName", "LegalCopyright"]) {
      expect(nsi).toContain("VIAddVersionKey /LANG=2052 \"" + key + "\"");
    }
    expect(nsi).toContain("SetCompressor /FINAL lzma");
    expect(nsi).toContain("--uninstall-cleanup");
    expect(nsi).not.toMatch(/^\s*File\s+.*rudderset-server\.exe/m);

    const build = fs.readFileSync(root + "src-tauri/build.rs", "utf8");
    expect(build).toContain('env!("CARGO_PKG_VERSION")');
    for (const key of ["FileVersion", "ProductVersion", "ProductName", "FileDescription", "OriginalFilename", "InternalName", "CompanyName", "LegalCopyright"]) {
      expect(build).toContain(key);
    }
  });

  it("shows the local version when it equals the latest GitHub release", () => {
    for (const tag of [APP_VERSION, "v" + APP_VERSION]) {
      expect(currentVersionMessage("zh-CN", tag)).toBe("当前已是最新版本（v" + APP_VERSION + "）");
      expect(currentVersionMessage("en-US", tag)).toBe("Up to date (v" + APP_VERSION + ")");
    }
  });

  it("distinguishes a local version newer than the latest GitHub release", () => {
    expect(compareVersions(APP_VERSION, "v0.0.1")).toBe(1);
    expect(currentVersionMessage("zh-CN", "v0.0.1")).toBe(
      "当前为较新版本（v" + APP_VERSION + "，GitHub 最新发布为 v0.0.1）",
    );
    expect(currentVersionMessage("en-US", "0.0.1")).toBe(
      "Newer than latest release (v" + APP_VERSION + "; GitHub latest is v0.0.1)",
    );
    expect(getStrings("zh-CN").settings.currentVersionStatus("v0.1.6", "v0.1.4", compareVersions("0.1.6", "v0.1.4"))).toBe(
      "当前为较新版本（v0.1.6，GitHub 最新发布为 v0.1.4）",
    );
  });
});
