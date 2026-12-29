import React, { useState } from "react";
import appIcon from "../assets/app-icon.png";
import { api } from "../api/client";
import { getStrings } from "../i18n";
import { IconExternal, IconGlobe, IconInfo, IconRefresh, IconSettings } from "../components/Icons";
import {
  compareVersions,
  FONT_SCALES,
  type AccentId,
  type AppLanguage,
  type CloseBehavior,
  type DensityMode,
  type FontFamilyId,
  type FontScale,
  type MaterialStyle,
  type ThemePreference,
} from "../uiPrefs";
import { tx, txBackend } from "../locale";

export const APP_VERSION = "0.1.7";

export function currentVersionMessage(language: AppLanguage, remoteTag: string): string {
  const normalize = (tag: string) => "v" + tag.trim().replace(/^v/i, "");
  return getStrings(language).settings.currentVersionStatus(
    normalize(APP_VERSION),
    normalize(remoteTag),
    compareVersions(APP_VERSION, remoteTag),
  );
}
export const REPO_URL = "https://github.com/GXYTNL/Rudderset";
export const RELEASES_URL = "https://github.com/GXYTNL/Rudderset/releases";
export const LATEST_RELEASE_API = "https://api.github.com/repos/GXYTNL/Rudderset/releases/latest";

export interface ReleaseAsset {
  name?: string;
  browser_download_url?: string;
  size?: number;
}

export interface SetupAsset {
  name: string;
  url: string;
  size?: number;
}

/**
 * Pick the Rudderset installer asset (Rudderset-Setup-*.exe) from a GitHub release.
 * Only assets hosted under https://github.com/GXYTNL/Rudderset/releases/download/ are accepted.
 * Prefers the asset whose name contains the release version.
 */
export function pickSetupAsset(assets: ReleaseAsset[] | undefined, tag: string): SetupAsset | null {
  if (!Array.isArray(assets)) return null;
  const prefix = "https://github.com/GXYTNL/Rudderset/releases/download/";
  const candidates = assets.filter((a) => {
    const name = (a.name || "").trim();
    const url = (a.browser_download_url || "").trim();
    return (
      /^rudderset-setup-.*\.exe$/i.test(name) &&
      url.startsWith(prefix) &&
      url.toLowerCase().endsWith("/" + name.toLowerCase())
    );
  });
  if (candidates.length === 0) return null;
  const ver = tag.trim().replace(/^v/i, "").toLowerCase();
  const preferred =
    (ver && candidates.find((a) => (a.name || "").toLowerCase().includes(ver))) || candidates[0];
  return {
    name: (preferred.name || "").trim(),
    url: (preferred.browser_download_url || "").trim(),
    size: typeof preferred.size === "number" ? preferred.size : undefined,
  };
}

export type SelfUpdatePhase =
  | { phase: "idle" }
  | { phase: "downloading" }
  | { phase: "ready"; path: string }
  | { phase: "installing" }
  | { phase: "error"; message: string };

export type SettingsTab = "all" | "general" | "appearance" | "language" | "about";

export type UpdateCheckState =
  | { status: "idle" }
  | { status: "checking" }
  | { status: "up_to_date"; latestTag: string; url: string; publishedAt?: string }
  | {
      status: "available";
      latestTag: string;
      url: string;
      name?: string;
      publishedAt?: string;
      setup: SetupAsset | null;
    }
  | { status: "error"; message: string };

const ACCENT_OPTIONS: Array<{ id: AccentId; color: string; zh: string; en: string }> = [
  { id: "windows", color: "#0067c0", zh: "跟随 Windows" , en: "Follow Windows" },
  { id: "blue", color: "#4cc2ff", zh: "Windows 蓝" , en: "Windows Blue" },
  { id: "emerald", color: "#57d18c", zh: "翡翠绿" , en: "Emerald" },
  { id: "violet", color: "#b49cff", zh: "极光紫" , en: "Aurora Violet" },
  { id: "coral", color: "#ff8e88", zh: "珊瑚红" , en: "Coral Red" },
  { id: "amber", color: "#f7c948", zh: "琥珀金" , en: "Amber Gold" },
];

export interface AppSettingsProps {
  themePref: ThemePreference;
  accent: AccentId;
  material: MaterialStyle;
  density: DensityMode;
  closeBehavior: CloseBehavior;
  fontFamily: FontFamilyId;
  fontScale: FontScale;
  language: AppLanguage;
  /** Live Windows accent color, shown on the "跟随 Windows" swatch. */
  windowsAccent?: string;
  onChangeTheme: (v: ThemePreference) => void;
  onChangeAccent: (v: AccentId) => void;
  onChangeMaterial: (v: MaterialStyle) => void;
  onChangeDensity: (v: DensityMode) => void;
  onChangeCloseBehavior: (v: CloseBehavior) => void;
  onChangeFontFamily: (v: FontFamilyId) => void;
  onChangeFontScale: (v: FontScale) => void;
  onChangeLanguage: (v: AppLanguage) => void;
  onOpenWizard: () => void;
  onResetPreferences: () => void;
  onPreviewCloseDialog: () => void;
}

export const AppSettings: React.FC<AppSettingsProps> = ({
  themePref,
  accent,
  material,
  density,
  closeBehavior,
  fontFamily,
  fontScale,
  language,
  windowsAccent,
  onChangeTheme,
  onChangeAccent,
  onChangeMaterial,
  onChangeDensity,
  onChangeCloseBehavior,
  onChangeFontFamily,
  onChangeFontScale,
  onChangeLanguage,
  onOpenWizard,
  onResetPreferences,
  onPreviewCloseDialog,
}) => {
  const [activeTab, setActiveTab] = useState<SettingsTab>("all");
  const [updateState, setUpdateState] = useState<UpdateCheckState>({ status: "idle" });
  const [selfUpdate, setSelfUpdate] = useState<SelfUpdatePhase>({ phase: "idle" });
  const [uninstallMsg, setUninstallMsg] = useState<string>("");
  const t = getStrings(language).settings;

  const showGeneral = activeTab === "all" || activeTab === "general";
  const showAppearance = activeTab === "all" || activeTab === "appearance";
  const showLanguage = activeTab === "all" || activeTab === "language";
  const showAbout = activeTab === "all" || activeTab === "about";

  const handleCheckUpdates = async () => {
    setUpdateState({ status: "checking" });
    const controller = new AbortController();
    const timeout = window.setTimeout(() => controller.abort(), 10000);
    try {
      const res = await fetch(LATEST_RELEASE_API, {
        headers: {
          Accept: "application/vnd.github+json",
        },
        signal: controller.signal,
      });
      if (!res.ok) {
        throw new Error(`HTTP ${res.status}`);
      }
      const data = (await res.json()) as {
        tag_name?: string;
        html_url?: string;
        name?: string;
        published_at?: string;
        assets?: ReleaseAsset[];
      };
      const tag = (data.tag_name || "").trim();
      if (!tag) {
        throw new Error(language === "en-US" ? "Empty release tag" : tx("未获取到有效版本标签"));
      }
      const url = data.html_url || RELEASES_URL;
      const cmp = compareVersions(APP_VERSION, tag);
      if (cmp < 0) {
        setUpdateState({
          status: "available",
          latestTag: tag,
          url,
          name: data.name,
          publishedAt: data.published_at,
          setup: pickSetupAsset(data.assets, tag),
        });
        setSelfUpdate({ phase: "idle" });
      } else {
        setUpdateState({
          status: "up_to_date",
          latestTag: tag,
          url,
          publishedAt: data.published_at,
        });
      }
    } catch (err) {
      const raw = err instanceof Error ? err.message : String(err);
      const friendly =
        raw.includes("AbortError") || raw.toLowerCase().includes("abort")
          ? language === "en-US"
            ? "Request timed out (10s). Please check your network or proxy."
            : tx("请求超时（10 秒），请检查网络连接或代理设置。")
          : raw;
      setUpdateState({ status: "error", message: friendly });
    } finally {
      window.clearTimeout(timeout);
    }
  };

  const handleDownloadAndInstall = async () => {
    if (updateState.status !== "available" || !updateState.setup) return;
    if (!api.isDesktopApp()) {
      await api.openExternalUrl(updateState.setup.url);
      return;
    }
    setSelfUpdate({ phase: "downloading" });
    try {
      const path = await api.downloadAppUpdate(updateState.setup.url, updateState.setup.size);
      setSelfUpdate({ phase: "ready", path });
    } catch (err) {
      setSelfUpdate({ phase: "error", message: err instanceof Error ? err.message : String(err) });
    }
  };

  const handleInstallNow = async () => {
    if (selfUpdate.phase !== "ready") return;
    setSelfUpdate({ phase: "installing" });
    try {
      await api.installAppUpdate(selfUpdate.path);
    } catch (err) {
      setSelfUpdate({ phase: "error", message: err instanceof Error ? err.message : String(err) });
    }
  };

  const handleLaunchUninstaller = async () => {
    try {
      await api.launchAppUninstaller();
      setUninstallMsg(
        language === "en-US"
          ? "Uninstaller started. Confirm there to remove Rudderset and all of its data."
          : tx("已启动卸载程序。请在卸载向导中确认，卸载会同时清除本软件的设置、缓存与注册表。"),
      );
    } catch (err) {
      setUninstallMsg(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <div className="app-settings-page">
      {/* Section Tabs */}
      <div className="tabs-bar app-settings-tabs" role="tablist" aria-label={t.tabs.all}>
        {(
          [
            ["all", t.tabs.all],
            ["general", t.tabs.general],
            ["appearance", t.tabs.appearance],
            ["language", t.tabs.language],
            ["about", t.tabs.about],
          ] as Array<[SettingsTab, string]>
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={activeTab === id}
            className={`tab-pill ${activeTab === id ? "active" : ""}`}
            onClick={() => setActiveTab(id)}
          >
            {label}
          </button>
        ))}
      </div>

      {/* 1. General & Window Behavior */}
      {showGeneral && (
        <section className="app-settings-section">
          <div className="app-settings-section-head">
            <div className="app-settings-section-icon">
              <IconSettings size={17} />
            </div>
            <div>
              <h2>{t.generalTitle}</h2>
              <p>{t.generalDesc}</p>
            </div>
          </div>

          <div className="app-settings-card">
            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.closeBehaviorLabel}</div>
                <div className="app-settings-row-desc">{t.closeBehaviorDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <div className="segmented-group" role="radiogroup" aria-label={t.closeBehaviorLabel}>
                  {(
                    [
                      ["ask", t.closeAsk],
                      ["tray", t.closeTray],
                      ["exit", t.closeExit],
                    ] as Array<[CloseBehavior, string]>
                  ).map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      role="radio"
                      aria-checked={closeBehavior === val}
                      className={`segmented-btn ${closeBehavior === val ? "active" : ""}`}
                      onClick={() => onChangeCloseBehavior(val)}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">
                  {t.trayStatusLabel}
                  <span className="badge badge-native" style={{ marginLeft: 8 }}>
                    {t.trayStatusBadge}
                  </span>
                </div>
                <div className="app-settings-row-desc">{t.trayStatusDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <button type="button" className="btn btn-sm" onClick={onPreviewCloseDialog}>
                  {t.previewCloseDialogBtn}
                </button>
              </div>
            </div>

            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.wizardLabel}</div>
                <div className="app-settings-row-desc">{t.wizardDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <button type="button" className="btn" onClick={onOpenWizard}>
                  {t.wizardBtn}
                </button>
              </div>
            </div>

            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.resetLabel}</div>
                <div className="app-settings-row-desc">{t.resetDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <button type="button" className="btn" onClick={onResetPreferences}>
                  {t.resetBtn}
                </button>
              </div>
            </div>
          </div>
        </section>
      )}

      {/* 2. Appearance & Typography */}
      {showAppearance && (
        <section className="app-settings-section">
          <div className="app-settings-section-head">
            <div className="app-settings-section-icon">
              <span className="app-settings-swatch-dot" />
            </div>
            <div>
              <h2>{t.appearanceTitle}</h2>
              <p>{t.appearanceDesc}</p>
            </div>
          </div>

          <div className="app-settings-card">
            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.themeLabel}</div>
                <div className="app-settings-row-desc">{t.themeDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <div className="segmented-group" role="radiogroup" aria-label={t.themeLabel}>
                  {(
                    [
                      ["light", t.themeLight],
                      ["dark", t.themeDark],
                      ["system", t.themeSystem],
                    ] as Array<[ThemePreference, string]>
                  ).map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      role="radio"
                      aria-checked={themePref === val}
                      className={`segmented-btn ${themePref === val ? "active" : ""}`}
                      onClick={() => onChangeTheme(val)}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.accentLabel}</div>
                <div className="app-settings-row-desc">{t.accentDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <div className="app-accent-pills">
                  {ACCENT_OPTIONS.map((opt) => (
                    <button
                      key={opt.id}
                      type="button"
                      className={`app-accent-pill ${accent === opt.id ? "active" : ""}`}
                      onClick={() => onChangeAccent(opt.id)}
                    >
                      <span
                        className={"app-accent-dot" + (opt.id === "windows" ? " app-accent-dot-windows" : "")}
                        style={{ background: opt.id === "windows" ? windowsAccent || opt.color : opt.color }}
                      />
                      <span>{language === "en-US" ? opt.en : opt.zh}</span>
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.materialLabel}</div>
                <div className="app-settings-row-desc">{t.materialDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <div className="segmented-group" role="radiogroup" aria-label={t.materialLabel}>
                  {(
                    [
                      ["soft-glass", t.materialSoftGlass],
                      ["frosted", t.materialFrosted],
                    ] as Array<[MaterialStyle, string]>
                  ).map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      role="radio"
                      aria-checked={material === val}
                      className={`segmented-btn ${material === val ? "active" : ""}`}
                      onClick={() => onChangeMaterial(val)}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.densityLabel}</div>
                <div className="app-settings-row-desc">{t.densityDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <div className="segmented-group" role="radiogroup" aria-label={t.densityLabel}>
                  {(
                    [
                      ["standard", t.densityStandard],
                      ["compact", t.densityCompact],
                    ] as Array<[DensityMode, string]>
                  ).map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      role="radio"
                      aria-checked={density === val}
                      className={`segmented-btn ${density === val ? "active" : ""}`}
                      onClick={() => onChangeDensity(val)}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.fontFamilyLabel}</div>
                <div className="app-settings-row-desc">{t.fontFamilyDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <div className="segmented-group" role="radiogroup" aria-label={t.fontFamilyLabel}>
                  {(
                    [
                      ["system", t.fontSystem],
                      ["yahei", t.fontYahei],
                      ["sans", t.fontSans],
                      ["mono", t.fontMono],
                    ] as Array<[FontFamilyId, string]>
                  ).map(([val, label]) => (
                    <button
                      key={val}
                      type="button"
                      role="radio"
                      aria-checked={fontFamily === val}
                      className={`segmented-btn ${fontFamily === val ? "active" : ""}`}
                      onClick={() => onChangeFontFamily(val)}
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.fontScaleLabel}</div>
                <div className="app-settings-row-desc">{t.fontScaleDesc}</div>
              </div>
              <div className="app-settings-row-control">
                <div className="segmented-group" role="radiogroup" aria-label={t.fontScaleLabel}>
                  {FONT_SCALES.map((scale) => (
                    <button
                      key={scale}
                      type="button"
                      role="radio"
                      aria-checked={fontScale === scale}
                      className={`segmented-btn ${fontScale === scale ? "active" : ""}`}
                      onClick={() => onChangeFontScale(scale)}
                    >
                      {scale}%
                    </button>
                  ))}
                </div>
              </div>
            </div>

            <div className="app-font-preview-box">
              <span className="app-font-preview-tag">{t.fontPreviewLabel}</span>
              <p className="app-font-preview-text">{t.fontPreviewSample}</p>
            </div>
          </div>
        </section>
      )}

      {/* 3. Language */}
      {showLanguage && (
        <section className="app-settings-section">
          <div className="app-settings-section-head">
            <div className="app-settings-section-icon">
              <IconGlobe size={17} />
            </div>
            <div>
              <h2>{t.languageTitle}</h2>
              <p>{t.languageDesc}</p>
            </div>
          </div>

          <div className="app-settings-card">
            <div className="app-settings-row">
              <div className="app-settings-row-info">
                <div className="app-settings-row-title">{t.languageLabel}</div>
                <div className="app-settings-row-desc">{t.languageNote}</div>
              </div>
              <div className="app-settings-row-control">
                <div className="segmented-group" role="radiogroup" aria-label={t.languageLabel}>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={language === "zh-CN"}
                    className={`segmented-btn ${language === "zh-CN" ? "active" : ""}`}
                    onClick={() => onChangeLanguage("zh-CN")}
                  >
                    {tx("简体中文")}</button>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={language === "en-US"}
                    className={`segmented-btn ${language === "en-US" ? "active" : ""}`}
                    onClick={() => onChangeLanguage("en-US")}
                  >
                    English
                  </button>
                </div>
              </div>
            </div>
          </div>
        </section>
      )}

      {/* 4. About & Updates */}
      {showAbout && (
        <section className="app-settings-section">
          <div className="app-settings-section-head">
            <div className="app-settings-section-icon">
              <IconInfo size={17} />
            </div>
            <div>
              <h2>{t.aboutTitle}</h2>
              <p>{t.aboutDesc}</p>
            </div>
          </div>

          <div className="app-settings-card app-about-card">
            <div className="app-about-hero">
              <div className="app-about-identity">
                <div className="app-about-icon-wrap">
                  <img src={appIcon} alt="Rudderset" width={54} height={54} draggable={false} />
                </div>
                <div>
                  <div className="app-about-name-row">
                    <h3>Rudderset</h3>
                    <span className="badge badge-native">v{APP_VERSION}</span>
                  </div>
                  <p className="app-about-tagline">Your Windows, Your Control.</p>
                </div>
              </div>

              <div className="app-about-update-actions">
                <button
                  type="button"
                  className="btn btn-primary"
                  disabled={updateState.status === "checking"}
                  onClick={handleCheckUpdates}
                >
                  <IconRefresh size={15} />
                  <span>{updateState.status === "checking" ? t.checkingUpdate : t.checkUpdateBtn}</span>
                </button>
              </div>
            </div>

            {updateState.status !== "idle" && updateState.status !== "checking" && (
              <div
                className={`app-update-banner ${
                  updateState.status === "available"
                    ? "update-available"
                    : updateState.status === "error"
                      ? "update-error"
                      : "update-latest"
                }`}
              >
                <div className="app-update-banner-text">
                  {updateState.status === "up_to_date" && (
                    <span>
                      ✓ {currentVersionMessage(language, updateState.latestTag)}
                    </span>
                  )}
                  {updateState.status === "available" && (
                    <span>
                      ★ {t.updateAvailable}：{updateState.latestTag}
                      {updateState.name ? ` — ${updateState.name}` : ""}
                    </span>
                  )}
                  {updateState.status === "error" && (
                    <span>
                      {t.updateErrorPrefix}
                      {updateState.message}
                    </span>
                  )}
                </div>
                {updateState.status === "available" && (
                  <div className="app-about-update-actions">
                    {updateState.setup && selfUpdate.phase !== "ready" && (
                      <button
                        type="button"
                        className="btn btn-sm btn-primary"
                        disabled={selfUpdate.phase === "downloading" || selfUpdate.phase === "installing"}
                        onClick={handleDownloadAndInstall}
                      >
                        <IconRefresh size={13} />
                        <span>
                          {selfUpdate.phase === "downloading"
                            ? language === "en-US"
                              ? "Downloading installer…"
                              : tx("正在下载安装包…")
                            : language === "en-US"
                              ? "Download update"
                              : tx("下载更新")}
                        </span>
                      </button>
                    )}
                    {selfUpdate.phase === "ready" && (
                      <button
                        type="button"
                        className="btn btn-sm btn-primary"
                        onClick={handleInstallNow}
                      >
                        <span>{language === "en-US" ? "Install and restart" : tx("安装并重启")}</span>
                      </button>
                    )}
                    <button
                      type="button"
                      className="btn btn-sm"
                      onClick={() =>
                        api.openExternalUrl(
                          updateState.status === "available" && updateState.setup
                            ? updateState.setup.url
                            : updateState.url,
                        )
                      }
                    >
                      <IconExternal size={13} />
                      <span>
                        {updateState.setup
                          ? language === "en-US"
                            ? "Download installer manually"
                            : tx("手动下载安装包")
                          : t.openReleasePage}
                      </span>
                    </button>
                  </div>
                )}
              </div>
            )}

            {updateState.status === "available" && (
              <p className="app-about-update-note" style={{ margin: "8px 0 0", fontSize: 12, opacity: 0.8 }}>
                {selfUpdate.phase === "ready"
                  ? language === "en-US"
                    ? "Installer downloaded and verified. Installing closes Rudderset, upgrades in place and keeps your Rudderset settings, snapshots and history."
                    : tx("安装包已下载并通过校验。安装时 Rudderset 会先退出，然后在原位置升级，保留本软件的设置、快照与历史记录。")
                  : selfUpdate.phase === "installing"
                    ? language === "en-US"
                      ? "Rudderset will close and the installer will start."
                      : tx("Rudderset 即将退出，随后启动安装程序。")
                    : selfUpdate.phase === "error"
                      ? (language === "en-US" ? "Update failed: " : tx("更新失败：")) + txBackend(selfUpdate.message)
                      : language === "en-US"
                        ? "This checks Rudderset releases on GitHub (not Windows Update). Upgrading keeps your Rudderset data; protocol and startup paths are refreshed automatically."
                        : tx("这里检查的是 Rudderset 自身在 GitHub 上的新版本（不是 Windows 更新）。升级会保留本软件数据，并自动修正协议与开机启动路径。")}
                {!updateState.setup &&
                  (language === "en-US"
                    ? " No installer asset was found in this release; please use the release page."
                    : tx(" 该版本没有找到安装包附件，请前往发布页下载。"))}
              </p>
            )}

            <div className="app-about-meta-grid">
              <div className="app-about-meta-item">
                <span className="app-about-meta-label">{t.versionLabel}</span>
                <strong className="app-about-meta-value">v{APP_VERSION}</strong>
              </div>
              <div className="app-about-meta-item">
                <span className="app-about-meta-label">{t.platformLabel}</span>
                <strong className="app-about-meta-value">{t.platformValue}</strong>
              </div>
              <div className="app-about-meta-item">
                <span className="app-about-meta-label">{t.licenseLabel}</span>
                <strong className="app-about-meta-value">{t.licenseValue}</strong>
              </div>
            </div>

            <div className="app-about-links">
              <button
                type="button"
                className="btn"
                onClick={() => api.openExternalUrl(REPO_URL)}
              >
                <IconExternal size={14} />
                <span>{t.repoLink}</span>
              </button>
              <button
                type="button"
                className="btn"
                onClick={() => api.openExternalUrl(RELEASES_URL)}
              >
                <IconExternal size={14} />
                <span>{t.releasesLink}</span>
              </button>
            </div>

            <div className="app-about-uninstall" style={{ marginTop: 12 }}>
              <button type="button" className="btn btn-sm" onClick={handleLaunchUninstaller}>
                <span>{language === "en-US" ? "Uninstall and remove all data" : tx("卸载并清除全部数据")}</span>
              </button>
              {uninstallMsg && (
                <p style={{ margin: "6px 0 0", fontSize: 12, opacity: 0.8 }}>{txBackend(uninstallMsg)}</p>
              )}
            </div>
          </div>
        </section>
      )}
    </div>
  );
};
