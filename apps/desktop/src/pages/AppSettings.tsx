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

export const APP_VERSION = "0.1.4";
export const REPO_URL = "https://github.com/GXYTNL/Rudderset";
export const RELEASES_URL = "https://github.com/GXYTNL/Rudderset/releases";
export const LATEST_RELEASE_API = "https://api.github.com/repos/GXYTNL/Rudderset/releases/latest";

export type SettingsTab = "all" | "general" | "appearance" | "language" | "about";

export type UpdateCheckState =
  | { status: "idle" }
  | { status: "checking" }
  | { status: "up_to_date"; latestTag: string; url: string; publishedAt?: string }
  | { status: "available"; latestTag: string; url: string; name?: string; publishedAt?: string }
  | { status: "error"; message: string };

const ACCENT_OPTIONS: Array<{ id: AccentId; color: string; zh: string; en: string }> = [
  { id: "windows", color: "#0067c0", zh: "跟随 Windows", en: "Follow Windows" },
  { id: "blue", color: "#4cc2ff", zh: "Windows 蓝", en: "Windows Blue" },
  { id: "emerald", color: "#57d18c", zh: "翡翠绿", en: "Emerald" },
  { id: "violet", color: "#b49cff", zh: "极光紫", en: "Aurora Violet" },
  { id: "coral", color: "#ff8e88", zh: "珊瑚红", en: "Coral Red" },
  { id: "amber", color: "#f7c948", zh: "琥珀金", en: "Amber Gold" },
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
      };
      const tag = (data.tag_name || "").trim();
      if (!tag) {
        throw new Error(language === "en-US" ? "Empty release tag" : "未获取到有效版本标签");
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
        });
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
            : "请求超时（10 秒），请检查网络连接或代理设置。"
          : raw;
      setUpdateState({ status: "error", message: friendly });
    } finally {
      window.clearTimeout(timeout);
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
                    简体中文
                  </button>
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
                      ✓ {t.upToDate}（{updateState.latestTag}）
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
                  <button
                    type="button"
                    className="btn btn-sm btn-primary"
                    onClick={() => api.openExternalUrl(updateState.url)}
                  >
                    <IconExternal size={13} />
                    <span>{t.openReleasePage}</span>
                  </button>
                )}
              </div>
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
          </div>
        </section>
      )}
    </div>
  );
};
