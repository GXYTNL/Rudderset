import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, isTauri } from "./api/client";
import { getStrings } from "./i18n";
import type {
  AdvancedSnapshot,
  AppMode,
  AppStateSnapshot,
  AuditEntry,
  OperationHistoryEntry,
  OperationPlan,
  OperationResult,
  SettingCategory,
  SettingDetail,
  SettingValue,
  SnapshotDiff,
  SnapshotSummary,
  SystemOverview,
} from "./types";
import appIcon from "./assets/app-icon.png";
import {
  CategoryIcon,
  IconFileText,
  IconHistory,
  IconList,
  IconHome,
  IconMoon,
  IconSearch,
  IconSettings,
  IconSun,
  IconZap,
} from "./components/Icons";
import { CategoryBrowser } from "./components/CategoryBrowser";
import { findSubcategoryForSetting } from "./categoryNav";
import { parseDeepLink } from "./deepLink";
import { SafetyWorkflowModal } from "./components/SafetyWorkflowModal";
import { CommandPalette } from "./components/CommandPalette";
import { SetupDialog, type SetupChoices } from "./components/SetupDialog";
import { CloseConfirmDialog } from "./components/CloseConfirmDialog";
import { FluentSelect } from "./components/FluentSelect";
import { HomeDashboard } from "./pages/HomeDashboard";
import { IntegrationCenter } from "./pages/IntegrationCenter";
import { AdvancedManagement } from "./pages/AdvancedManagement";
import { SnapshotsView } from "./pages/SnapshotsView";
import { AuditLogView } from "./pages/AuditLogView";
import { OperationHistoryView } from "./pages/OperationHistoryView";
import { GlobalSearchView } from "./pages/GlobalSearchView";
import { AppSettings } from "./pages/AppSettings";
import {
  isRegularSettingCategory,
  isFirstRun,
  loadAccent,
  loadCloseBehavior,
  loadDensityMode,
  loadFontFamily,
  loadFontScale,
  loadLanguage,
  loadMaterialStyle,
  loadThemePreference,
  markSetupCompleted,
  pickDefaultSplitCategory,
  resetAppPreferences,
  resolveFontStack,
  resolveTheme,
  saveAccent,
  saveCloseBehavior,
  saveDensityMode,
  saveFontFamily,
  saveFontScale,
  saveLanguage,
  saveMaterialStyle,
  saveThemePreference,
  systemPrefersDark,
  applyWindowsAccent,
  normalizeHex,
  FALLBACK_WINDOWS_ACCENT,
  type AccentId,
  type AppLanguage,
  type CloseBehavior,
  type DensityMode,
  type FontFamilyId,
  type FontScale,
  type MaterialStyle,
  type ThemePreference,
} from "./uiPrefs";
import { setUiLanguage, rememberTitles, rememberSubcategories, tx, txBackend, locTitleById, locCategoryTitle, locCategoryDescription, isEnglishUi } from "./locale";

import {
  findStartupChange,
  isReadOnlyOperation,
  isReadOnlyPlan,
  planNeedsConfirmation,
  rememberOperationSettings,
} from "./operationPolicy";
import { formatWifiStatus } from "./wifiDisplay";

const startupId = "apps.startup_impact_view";

const ACCENTS = [
  { id: "windows", color: FALLBACK_WINDOWS_ACCENT, label: "跟随 Windows" },
  { id: "blue", color: "#4cc2ff", label: "Windows 蓝" },
  { id: "emerald", color: "#57d18c", label: "翡翠绿" },
  { id: "violet", color: "#b49cff", label: "极光紫" },
  { id: "coral", color: "#ff8e88", label: "珊瑚红" },
  { id: "amber", color: "#f7c948", label: "琥珀金" },
] as { id: AccentId; color: string; label: string }[];


interface AppTitleBarProps {
  viewName: string;
  maximized: boolean;
  language: AppLanguage;
  onMinimize: () => void;
  onToggleMaximize: () => void;
  onClose: () => void;
}

const AppTitleBar: React.FC<AppTitleBarProps> = ({
  viewName: _viewName,
  maximized,
  language,
  onMinimize,
  onToggleMaximize,
  onClose,
}) => {
  const en = language === "en-US";
  const isButton = (target: EventTarget | null) =>
    target instanceof Element && Boolean(target.closest("button"));
  return (
    <div
      className="app-titlebar"
      data-tauri-drag-region
      onMouseDown={(e) => {
        if (e.button !== 0 || e.detail > 1 || isButton(e.target)) return;
        if (isTauri()) void api.windowStartDragging();
      }}
      onDoubleClick={(e) => {
        if (isButton(e.target)) return;
        onToggleMaximize();
      }}
    >
      <div className="app-titlebar-left" data-tauri-drag-region>
        <img className="app-titlebar-icon" src={appIcon} alt="" width={18} height={18} draggable={false} data-tauri-drag-region />
        <span className="app-titlebar-name" data-tauri-drag-region>Rudderset</span>
      </div>
      <div className="app-titlebar-drag" data-tauri-drag-region />
      <div className="app-titlebar-controls">
        <button
          type="button"
          className="titlebar-btn"
          aria-label={en ? "Minimize" : tx("最小化")}
          title={en ? "Minimize" : tx("最小化")}
          onClick={onMinimize}
        >
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <path d="M0 5.5h10" stroke="currentColor" strokeWidth="1" />
          </svg>
        </button>
        <button
          type="button"
          className="titlebar-btn"
          aria-label={maximized ? (en ? "Restore" : tx("还原")) : en ? "Maximize" : tx("最大化")}
          title={maximized ? (en ? "Restore" : tx("还原")) : en ? "Maximize" : tx("最大化")}
          onClick={onToggleMaximize}
        >
          {maximized ? (
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
              <path d="M2.5 2.5V0.5h7v7h-2" fill="none" stroke="currentColor" strokeWidth="1" />
              <rect x="0.5" y="2.5" width="7" height="7" fill="none" stroke="currentColor" strokeWidth="1" />
            </svg>
          ) : (
            <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
              <rect x="0.5" y="0.5" width="9" height="9" fill="none" stroke="currentColor" strokeWidth="1" />
            </svg>
          )}
        </button>
        <button
          type="button"
          className="titlebar-btn titlebar-btn-close"
          aria-label={en ? "Close" : tx("关闭")}
          title={en ? "Close" : tx("关闭")}
          onClick={onClose}
        >
          <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
            <path d="M0.5 0.5l9 9M9.5 0.5l-9 9" stroke="currentColor" strokeWidth="1" />
          </svg>
        </button>
      </div>
    </div>
  );
};

export const App: React.FC = () => {
  const [themePref, setThemePref] = useState<ThemePreference>(() => loadThemePreference());
  const [systemDark, setSystemDark] = useState<boolean>(() => systemPrefersDark());
  const [windowsAccent, setWindowsAccent] = useState<string>(FALLBACK_WINDOWS_ACCENT);
  const [windowsModeKnown, setWindowsModeKnown] = useState<boolean>(false);
  const [maximized, setMaximized] = useState<boolean>(false);
  const theme = resolveTheme(themePref, systemDark);
  const [accent, setAccent] = useState<AccentId>(() => loadAccent());
  const [appearanceOpen, setAppearanceOpen] = useState(false);
  const [setupOpen, setSetupOpen] = useState<boolean>(() => isFirstRun());
  const [setupFirstRun, setSetupFirstRun] = useState<boolean>(() => isFirstRun());
  const [density, setDensity] = useState<DensityMode>(() => loadDensityMode());
  const [material, setMaterial] = useState<MaterialStyle>(() => loadMaterialStyle());
  const [closeBehavior, setCloseBehavior] = useState<CloseBehavior>(() => loadCloseBehavior());
  const [fontFamily, setFontFamily] = useState<FontFamilyId>(() => loadFontFamily());
  const [fontScale, setFontScale] = useState<FontScale>(() => loadFontScale());
  const [language, setLanguage] = useState<AppLanguage>(() => loadLanguage());
  // Keep the module-level translator in sync before children render.
  setUiLanguage(language);
  const [closeDialogOpen, setCloseDialogOpen] = useState<boolean>(() => {
    try {
      return typeof window !== "undefined" && new URLSearchParams(window.location.search).get("previewCloseDialog") === "1";
    } catch {
      return false;
    }
  });
  const closeBehaviorRef = useRef<CloseBehavior>(closeBehavior);
  const [activeView, setActiveView] = useState<string>(() => {
    try {
      const q = typeof window !== "undefined" ? new URLSearchParams(window.location.search).get("view") : null;
      return q || "home";
    } catch {
      return "home";
    }
  });
  const strings = useMemo(() => getStrings(language), [language]);
  const [splitView, setSplitView] = useState(false);
  const [secondaryCategory, setSecondaryCategory] = useState<SettingCategory | null>(null);
  const [focusSettingId, setFocusSettingId] = useState<string | null>(null);
  const [deepLinkSearchQuery, setDeepLinkSearchQuery] = useState<string>("");
  const pendingDeepLinkItemRef = useRef<string | null>(null);
  const [primarySubcategory, setPrimarySubcategory] = useState<string | null>(null);
  const [secondarySubcategory, setSecondarySubcategory] = useState<string | null>(null);
  const [primaryFlat, setPrimaryFlat] = useState(false);
  const [secondaryFlat, setSecondaryFlat] = useState(false);
  const [expandedSections, setExpandedSections] = useState<Record<string, boolean>>({});
  const keepSubcategoryRef = useRef(false);
  const setupSnapshotRef = useRef<{ theme: ThemePreference; accent: AccentId; density: DensityMode; material: MaterialStyle } | null>(null);
  const [paletteOpen, setPaletteOpen] = useState(false);

  const [appState, setAppState] = useState<AppStateSnapshot | null>(null);
  const [overview, setOverview] = useState<SystemOverview | null>(null);
  const [advanced, setAdvanced] = useState<AdvancedSnapshot | null>(null);
  const [advancedLoading, setAdvancedLoading] = useState(false);
  const [advancedError, setAdvancedError] = useState<string | null>(null);
  const [advancedReloadKey, setAdvancedReloadKey] = useState(0);
  const [allSettings, setAllSettings] = useState<SettingDetail[]>([]);
  rememberTitles(allSettings);
  rememberOperationSettings(allSettings);
  rememberSubcategories(allSettings);
  const [snapshots, setSnapshots] = useState<SnapshotSummary[]>([]);
  const [activeDiff, setActiveDiff] = useState<SnapshotDiff | null>(null);
  const [auditLogs, setAuditLogs] = useState<AuditEntry[]>([]);
  const [operationHistory, setOperationHistory] = useState<OperationHistoryEntry[]>([]);

  const [pendingPlan, setPendingPlan] = useState<OperationPlan | null>(null);
  const [execResult, setExecResult] = useState<OperationResult | null>(null);
  const [executing, setExecuting] = useState(false);
  const confirmBusyRef = useRef(false);
  const [toast, setToast] = useState<{ msg: string; undo?: () => void } | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);

  const showToast = useCallback((msg: string, undo?: () => void) => {
    setToast({ msg, undo });
    window.setTimeout(() => {
      setToast((cur) => (cur && cur.msg === msg ? null : cur));
    }, undo ? 8000 : 4200);
  }, []);

  const refreshAll = useCallback(async () => {
    try {
      const [st, ov, settings, snaps, logs, hist] = await Promise.all([
        api.getAppState(),
        api.getSystemOverview(),
        api.listSettings(),
        api.listSnapshots(),
        api.listAuditLogs(100),
        api.listOperationHistory(200),
      ]);
      setAppState(st);
      setOverview(ov);
      setAllSettings(settings);
      setSnapshots(snaps);
      setAuditLogs(logs);
      setOperationHistory(hist);
      setLoadError(null);
    } catch (e) {
      setLoadError(e instanceof Error ? e.message : String(e));
    }
  }, []);

  // Lazily hydrate live category values (cached on backend for 60s) when opening a category.
  useEffect(() => {
    if (!activeView.startsWith("cat:")) return;
    const cat = activeView.slice(4) as SettingCategory;
    let cancelled = false;
    api
      .listSettings(cat)
      .then((live) => {
        if (cancelled) return;
        const map = new Map(live.map((d) => [d.item.id, d]));
        setAllSettings((prev) => prev.map((row) => map.get(row.item.id) ?? row));
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [activeView]);

  // Lazily fetch heavy process/startup snapshot only when opening Advanced view.
  useEffect(() => {
    if (activeView !== "cat:advanced_management" && activeView !== "advanced") return;
    let cancelled = false;
    setAdvancedLoading(true);
    setAdvancedError(null);
    api
      .getAdvancedSnapshot()
      .then((adv) => {
        if (!cancelled) setAdvanced(adv);
      })
      .catch((e) => {
        if (!cancelled) setAdvancedError(e instanceof Error ? e.message : String(e));
      })
      .finally(() => {
        if (!cancelled) setAdvancedLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [activeView, advancedReloadKey]);

  /** After a setting change: refresh overview/history and only the touched settings — avoid re-reading all catalog values. */
  const refreshAfterChange = useCallback(async (settingIds: string[] = []) => {
    try {
      const unique = Array.from(new Set(settingIds.filter(Boolean)));
      const [ov, hist, details] = await Promise.all([
        api.getSystemOverview(),
        api.listOperationHistory(200),
        Promise.all(
          unique.map((id) =>
            api.getSettingDetail(id).catch(() => null)
          )
        ),
      ]);
      setOverview(ov);
      setOperationHistory(hist);
      const replaced = new Map(
        details.filter(Boolean).map((d) => [d!.item.id, d!])
      );
      if (replaced.size > 0) {
        setAllSettings((prev) =>
          prev.map((row) => replaced.get(row.item.id) ?? row)
        );
      }
    } catch {
      await refreshAll();
    }
  }, [refreshAll]);

  useEffect(() => {
    if (keepSubcategoryRef.current) {
      keepSubcategoryRef.current = false;
      return;
    }
    if (activeView.startsWith("cat:")) {
      setPrimarySubcategory(null);
      setPrimaryFlat(false);
    }
  }, [activeView]);

  const navigateToSetting = useCallback((cat: SettingCategory, settingId: string) => {
    setActiveView((prev) => {
      if (prev !== `cat:${cat}`) keepSubcategoryRef.current = true;
      return `cat:${cat}`;
    });
    const sub = findSubcategoryForSetting(
      allSettings.filter((d) => d.item.category === cat),
      settingId
    );
    setPrimarySubcategory(sub);
    setPrimaryFlat(false);
    setFocusSettingId(settingId);
  }, [allSettings]);

  useEffect(() => {
    if (!focusSettingId || !activeView.startsWith("cat:")) return;
    const id = focusSettingId;
    const timer = window.setTimeout(() => {
      const el = document.getElementById("setting-" + id);
      if (el) {
        el.scrollIntoView({ behavior: "smooth", block: "center" });
      }
    }, 50);
    const clear = window.setTimeout(() => {
      setFocusSettingId((cur) => (cur === id ? null : cur));
    }, 2600);
    return () => {
      window.clearTimeout(timer);
      window.clearTimeout(clear);
    };
  }, [focusSettingId, activeView]);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
    saveThemePreference(themePref);
  }, [theme, themePref]);

  // Follow Windows light/dark changes while the preference is "跟随系统".
  // In the browser preview prefers-color-scheme is the source; inside Tauri the
  // registry value read by get_windows_theme_info takes precedence.
  useEffect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = (e: MediaQueryListEvent) => {
      if (!isTauri()) setSystemDark(e.matches);
    };
    mq.addEventListener("change", onChange);
    return () => mq.removeEventListener("change", onChange);
  }, []);

  // Read the Windows theme + accent color; re-sync whenever the window regains focus.
  useEffect(() => {
    let cancelled = false;
    const sync = () => {
      api
        .getWindowsThemeInfo()
        .then((info) => {
          if (cancelled) return;
          setWindowsAccent(normalizeHex(info.accentHex));
          if (info.source !== "fallback" || isTauri()) {
            setSystemDark(info.mode === "dark");
            setWindowsModeKnown(true);
            void api.setTrayTheme(info.mode);
          }
        })
        .catch(() => {});
    };
    sync();
    const onFocus = () => sync();
    const onVisible = () => {
      if (document.visibilityState === "visible") sync();
    };
    window.addEventListener("focus", onFocus);
    document.addEventListener("visibilitychange", onVisible);
    const timer = window.setInterval(sync, 15000);
    return () => {
      cancelled = true;
      window.removeEventListener("focus", onFocus);
      document.removeEventListener("visibilitychange", onVisible);
      window.clearInterval(timer);
    };
  }, []);
  void windowsModeKnown;

  // "跟随 Windows": paint the live Windows accent color into the accent tokens.
  useEffect(() => {
    applyWindowsAccent(document.documentElement, accent === "windows" ? windowsAccent : null, theme);
  }, [accent, windowsAccent, theme]);

  // Track maximize state for the custom title bar restore/maximize glyph.
  useEffect(() => {
    if (!isTauri()) return;
    let timer: number | undefined;
    const refresh = () => {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        api.windowIsMaximized().then(setMaximized).catch(() => {});
      }, 80);
    };
    refresh();
    window.addEventListener("resize", refresh);
    return () => {
      window.clearTimeout(timer);
      window.removeEventListener("resize", refresh);
    };
  }, []);

  useEffect(() => {
    document.documentElement.setAttribute("data-accent", accent);
    saveAccent(accent);
  }, [accent]);

  useEffect(() => {
    document.documentElement.setAttribute("data-density", density);
    saveDensityMode(density);
  }, [density]);

  useEffect(() => {
    document.documentElement.setAttribute("data-ui-mode", appState?.mode ?? "STANDARD");
  }, [appState?.mode]);

  useEffect(() => {
    document.documentElement.setAttribute("data-material", material);
    saveMaterialStyle(material);
  }, [material]);

  useEffect(() => {
    closeBehaviorRef.current = closeBehavior;
    saveCloseBehavior(closeBehavior);
  }, [closeBehavior]);

  useEffect(() => {
    document.documentElement.style.setProperty("--app-font-family", resolveFontStack(fontFamily));
    document.documentElement.setAttribute("data-font", fontFamily);
    saveFontFamily(fontFamily);
  }, [fontFamily]);

  useEffect(() => {
    document.documentElement.style.setProperty("--app-font-scale", String(fontScale / 100));
    document.documentElement.setAttribute("data-font-scale", String(fontScale));
    saveFontScale(fontScale);
  }, [fontScale]);

  useEffect(() => {
    document.documentElement.lang = language;
    saveLanguage(language);
    void api.setTrayLanguage(language);
  }, [language]);

  useEffect(() => {
    if (!isTauri()) return;
    let active = true;
    const unlisteners: Array<() => void> = [];
    Promise.all([
      listen("rudderset://close-requested", () => {
        const pref = closeBehaviorRef.current;
        if (pref === "tray") {
          void api.hideToTray();
        } else if (pref === "exit") {
          void api.exitApp();
        } else {
          setCloseDialogOpen(true);
        }
      }),
      listen("rudderset://navigate-app-settings", () => {
        setActiveView("app_settings");
      }),
    ])
      .then((fns) => {
        if (!active) {
          fns.forEach((fn) => fn());
        } else {
          unlisteners.push(...fns);
        }
      })
      .catch(() => {});
    return () => {
      active = false;
      unlisteners.forEach((fn) => fn());
    };
  }, []);

  useEffect(() => {
    refreshAll();
  }, [refreshAll]);

  // Handle startup rudderset:// deep link passed via CLI argv
  useEffect(() => {
    let cancelled = false;
    api
      .getStartupDeepLink()
      .then((raw) => {
        if (cancelled || !raw) return;
        const target = parseDeepLink(raw);
        if (!target) return;
        if (target.kind === "view") {
          setActiveView(target.view);
        } else if (target.kind === "search") {
          setDeepLinkSearchQuery(target.query);
          setActiveView("search");
        } else if (target.kind === "item") {
          pendingDeepLinkItemRef.current = target.settingId;
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    const targetId = pendingDeepLinkItemRef.current;
    if (!targetId || allSettings.length === 0) return;
    const found = allSettings.find((d) => d.item.id === targetId);
    pendingDeepLinkItemRef.current = null;
    if (found) {
      navigateToSetting(found.item.category, found.item.id);
    } else {
      setDeepLinkSearchQuery(targetId);
      setActiveView("search");
    }
  }, [allSettings, navigateToSetting]);

  // Keep CPU / RAM live while the Home overview is visible.
  useEffect(() => {
    if (activeView !== "home") return;
    let cancelled = false;
    let inFlight = false;
    const timer = window.setInterval(() => {
      if (cancelled || inFlight) return;
      inFlight = true;
      api
        .getSystemOverview()
        .then((ov) => {
          if (!cancelled) setOverview(ov);
        })
        .catch(() => {})
        .finally(() => {
          inFlight = false;
        });
    }, 3000);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [activeView]);

  useEffect(() => {
    if (activeView !== "history") return;
    api.listOperationHistory(200).then(setOperationHistory).catch(() => {});
  }, [activeView]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((v) => !v);
      } else if (e.key === "Escape") {
        setPaletteOpen(false);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const operationQueueRef = useRef<Promise<void>>(Promise.resolve());
  const activeOperationsRef = useRef<Set<string>>(new Set());
  const activeRangesRef = useRef<Set<string>>(new Set());
  const pendingRangesRef = useRef<Map<string, SettingValue>>(new Map());

  const errorText = (e: unknown) => txBackend(e instanceof Error ? e.message : String(e));

  const operationFailure = (res: OperationResult): string => {
    const base = res.rolled_back && res.rollback_verified
      ? tx("执行失败，已恢复原设置")
      : tx("执行失败");
    if (!res.error_message) return base;
    const msg = txBackend(res.error_message);
    // Keep backend dumps out of transient notifications.
    if (/iface=|profiles=|\|\|/.test(msg) || msg.length > 120) return base;
    return base + (isEnglishUi() ? ": " : "：") + msg;
  };

  const executeDirectPlan = async (plan: OperationPlan, isUndo = false, undoOverride?: () => Promise<void>) => {
    const ids = (plan.changes ?? []).map((c) => c.setting_id);
    try {
      const res = await api.confirmAndExecutePlan(plan.plan_id, true);
      const touched = ids.length ? ids : (res.applied_changes ?? []).map((c) => c.setting_id);
      await refreshAfterChange(touched);
      if (!res.success) {
        showToast(operationFailure(res));
        return;
      }
      if (isUndo) {
        showToast(tx("已撤销更改"));
        return;
      }

      const first = plan.changes[0];
      const title = first ? locTitleById(first.setting_id, first.title_zh) : tx("设置");
      const en = isEnglishUi();
      if (isReadOnlyPlan(plan)) {
        let message = en ? title + " updated" : "已更新「" + title + "」";
        if (first?.setting_id === "network.wifi_uri") {
          const applied = res.applied_changes?.find((c) => c.setting_id === first.setting_id);
          const value = applied?.verified_value;
          const wifi = value?.type === "string" ? formatWifiStatus(value.value) : null;
          message = (en ? "Wi-Fi scan complete" : "无线网络扫描完成") +
            (wifi ? " · " + wifi : "");
        }
        showToast(message);
        return;
      }

      const startup = plan.changes.length === 1 && first ? findStartupChange(first) : null;
      const message = startup
        ? tx("已更新启动项") + "「" + (startup.row?.name || title) + "」"
        : plan.changes.length === 1
          ? (en ? title + " applied" : "已应用「" + title + "」")
          : (en ? "Applied " + plan.changes.length + " changes" : "已应用 " + plan.changes.length + " 项更改");

      let history: OperationHistoryEntry[] = [];
      try {
        history = (await api.listOperationHistory(200)).filter(
          (e) => e.plan_id === plan.plan_id && e.success && !e.rolled_back && e.restore_available === true
        );
      } catch {
        // The change succeeded; lack of undo information must not turn it into a failure.
      }

      let undo: (() => void) | undefined;
      const runUndo = (action: () => Promise<void>) => () => {
        void enqueueOperation(async () => {
          try {
            await action();
          } catch (e) {
            showToast(tx("撤销失败：") + errorText(e));
          }
        });
      };

      if (undoOverride) {
        undo = runUndo(undoOverride);
      } else if (startup) {
        const inverse = (startup.enable ? "disable:" : "enable:") + startup.id;
        undo = runUndo(async () => {
          const undoPlan = await api.createOperationPlan(startupId, { type: "string", value: inverse }, false);
          await executeOrPrompt(undoPlan, true);
        });
      } else if (history.length > 0 && history.length === plan.changes.length) {
        undo = runUndo(async () => {
          if (history.length === 1) {
            const undoPlan = await api.planRestoreFromHistory(history[0].id);
            await executeOrPrompt(undoPlan, true);
            return;
          }
          const restored: string[] = [];
          try {
            for (const entry of [...history].reverse()) {
              const undoPlan = await api.planRestoreFromHistory(entry.id);
              if (planNeedsConfirmation(undoPlan)) {
                setExecResult(null);
                setPendingPlan(undoPlan);
                return;
              }
              const restoredResult = await api.confirmAndExecutePlan(undoPlan.plan_id, true);
              if (!restoredResult.success) throw new Error(operationFailure(restoredResult));
              restored.push(entry.setting_id);
            }
            showToast(tx("已撤销更改"));
          } finally {
            await refreshAfterChange(restored.length ? restored : ids);
          }
        });
      }
      showToast(message, undo);
    } catch (e) {
      showToast((isUndo ? tx("撤销失败：") : tx("操作失败：")) + errorText(e));
    }
  };

  const enqueueOperation = (action: () => Promise<void>): Promise<void> => {
    const next = operationQueueRef.current.then(action, action);
    operationQueueRef.current = next.catch(() => {});
    return next;
  };

  const executeOrPrompt = async (plan: OperationPlan, isUndo = false, undoOverride?: () => Promise<void>) => {
    if (planNeedsConfirmation(plan)) {
      setExecResult(null);
      setPendingPlan(plan);
      return;
    }
    await executeDirectPlan(plan, isUndo, undoOverride);
  };

  const dispatchPlan = async (
    create: () => Promise<OperationPlan>,
    lockKey?: string,
    planningError = tx("操作失败："),
    undoOverride?: () => Promise<void>
  ) => {
    if (lockKey && activeOperationsRef.current.has(lockKey)) return;
    if (lockKey) activeOperationsRef.current.add(lockKey);
    try {
      await enqueueOperation(async () => {
        let plan: OperationPlan;
        try {
          plan = await create();
        } catch (e) {
          showToast(planningError + errorText(e));
          return;
        }
        await executeOrPrompt(plan, false, undoOverride);
      });
    } finally {
      if (lockKey) activeOperationsRef.current.delete(lockKey);
    }
  };

  const handleProposeChange = async (
    settingId: string,
    targetValue: SettingValue,
    simulateFailure = false
  ) => {
    // "refresh" is a read, not a change: reload the value without the safety modal.
    if (
      !simulateFailure &&
      targetValue.type === "string" &&
      targetValue.value.trim().toLowerCase() === "refresh"
    ) {
      try {
        await refreshAfterChange([settingId]);
      } catch (e) {
        showToast(tx("刷新失败：") + errorText(e));
      }
      return;
    }
    const detail = allSettings.find((d) => d.item.id === settingId);
    if (!simulateFailure && detail?.item.control.kind === "range" &&
        (detail.item.risk_level === "LOW" || detail.item.risk_level === "MEDIUM")) {
      // Apply the latest slider value after the in-flight change finishes.
      pendingRangesRef.current.set(settingId, targetValue);
      if (activeRangesRef.current.has(settingId)) return;
      activeRangesRef.current.add(settingId);
      try {
        while (pendingRangesRef.current.has(settingId)) {
          const next = pendingRangesRef.current.get(settingId)!;
          pendingRangesRef.current.delete(settingId);
          await dispatchPlan(
            () => api.createOperationPlan(settingId, next, false),
            undefined,
            tx("无法创建操作计划：")
          );
        }
      } finally {
        activeRangesRef.current.delete(settingId);
      }
      return;
    }
    await dispatchPlan(
      () => api.createOperationPlan(settingId, targetValue, simulateFailure),
      settingId + ":" + JSON.stringify(targetValue) + ":" + String(simulateFailure),
      tx("无法创建操作计划：")
    );
  };

  const handleQuickApply = async (
    settingId: string,
    targetValue: SettingValue,
    undoValue: SettingValue,
    _successMessage: string
  ) => {
    await dispatchPlan(
      () => api.createOperationPlan(settingId, targetValue, false),
      settingId,
      tx("操作失败："),
      async () => {
        const undoPlan = await api.createOperationPlan(settingId, undoValue, false);
        await executeOrPrompt(undoPlan, true);
      }
    );
  };

  const resolveStartupIcon = useCallback(async (command: string) => {
    try {
      return await api.getShellFileIcon(command);
    } catch {
      return null;
    }
  }, []);

  const handleOneClickReplace = async (enableAll: boolean) => {
    await dispatchPlan(() => api.createOneClickIntegrationPlan(enableAll), "integration");
  };

  const handleConfirmPlan = async (doubleConfirmInput: string) => {
    if (!pendingPlan || confirmBusyRef.current) return;
    confirmBusyRef.current = true;
    setExecuting(true);
    const plan = pendingPlan;
    try {
      await enqueueOperation(async () => {
        const plannedIds = (plan.changes ?? []).map((c) => c.setting_id);
        const res = await api.confirmAndExecutePlan(
          plan.plan_id,
          true,
          doubleConfirmInput || undefined
        );
        const touched = plannedIds.length
          ? plannedIds
          : (res.applied_changes ?? []).map((c) => c.setting_id);
        await refreshAfterChange(touched);
        setPendingPlan(null);
        setExecResult(null);

        if (!res.success) {
          showToast(operationFailure(res));
          return;
        }
        let undo: (() => void) | undefined;
        const startup = plan.changes.length === 1 ? findStartupChange(plan.changes[0]) : null;
        try {
          if (startup) {
            undo = () => {
              void dispatchPlan(
                () => api.createOperationPlan(startupId, {
                  type: "string",
                  value: (startup.enable ? "disable:" : "enable:") + startup.id,
                }, false),
                startupId
              );
            };
          } else if (!plan.changes.every((c) => isReadOnlyOperation(c.setting_id, c.target_value))) {
            const history = (await api.listOperationHistory(200)).filter(
              (e) => e.plan_id === plan.plan_id && e.success && !e.rolled_back && e.restore_available === true
            );
            if (history.length === 1 && plan.changes.length === 1) {
              undo = () => {
                void dispatchPlan(() => api.planRestoreFromHistory(history[0].id), history[0].setting_id);
              };
            }
          }
        } catch {
          // Undo is optional; the confirmed operation already completed.
        }
        showToast(tx("操作已完成"), undo);
      });
    } catch (e) {
      showToast(tx("确认被拒绝：") + errorText(e));
    } finally {
      confirmBusyRef.current = false;
      setExecuting(false);
    }
  };

  const handleOpenUri = async (uri: string) => {
    try {
      const msg = await api.openSettingsUri(uri);
      showToast(txBackend(msg));
    } catch (e) {
      showToast(`${tx("URI 打开失败：")}${txBackend(e instanceof Error ? e.message : String(e))}`);
    }
  };

  const handleToggleFavorite = async (settingId: string) => {
    try {
      const fav = await api.toggleFavorite(settingId);
      setAllSettings((prev) =>
        prev.map((row) =>
          row.item.id === settingId ? { ...row, is_favorite: fav } : row
        )
      );
    } catch {}
  };

  const handleSetMode = async (mode: AppMode) => {
    try {
      await api.setAppMode(mode);
      await refreshAll();
      showToast(
        mode === "ADVANCED"
          ? tx("已切换至高级模式（权限不变，安全确认仍完整生效）")
          : tx("已切换至标准模式")
      );
    } catch {}
  };

  const handleCreateSnapshot = async (name: string, desc: string) => {
    try {
      const snap = await api.createManualSnapshot(name, desc);
      await refreshAll();
      showToast(`${tx("已创建快照「")}${txBackend(snap.name)}${tx("」（SHA-256 校验通过）")}`);
    } catch (e) {
      showToast(`${tx("创建快照失败：")}${txBackend(e instanceof Error ? e.message : String(e))}`);
    }
  };

  const handleDiffSnapshot = async (id: string) => {
    try {
      const diff = await api.diffSnapshot(id);
      setActiveDiff(diff);
    } catch (e) {
      showToast(`${tx("对比失败：")}${txBackend(e instanceof Error ? e.message : String(e))}`);
    }
  };

  const handlePlanRestore = async (id: string) => {
    await dispatchPlan(() => api.planSnapshotRestore(id), "restore");
  };

  const currentCategory = activeView.startsWith("cat:")
    ? (activeView.slice(4) as SettingCategory)
    : null;

  const isRegularCategory = isRegularSettingCategory(currentCategory);

  const regularCategories = useMemo(
    () => (appState?.categories ?? []).filter((c) => isRegularSettingCategory(c.category)),
    [appState]
  );

  const effectiveSecondaryCategory =
    isRegularCategory && splitView
      ? secondaryCategory && secondaryCategory !== currentCategory
        ? secondaryCategory
        : pickDefaultSplitCategory(currentCategory, regularCategories)
      : null;

  const categorySettings = useMemo(
    () => (currentCategory ? allSettings.filter((d) => d.item.category === currentCategory) : []),
    [allSettings, currentCategory]
  );

  const secondarySettings = useMemo(
    () =>
      effectiveSecondaryCategory
        ? allSettings.filter((d) => d.item.category === effectiveSecondaryCategory)
        : [],
    [allSettings, effectiveSecondaryCategory]
  );



  useEffect(() => {
    setSecondarySubcategory(null);
    setSecondaryFlat(false);
  }, [effectiveSecondaryCategory]);

  const quickSettings = useMemo(
    () => allSettings.filter((d) => d.item.tags.includes("quick")).slice(0, 6),
    [allSettings]
  );

  const pageTitle = (() => {
    if (activeView === "home") return { title: strings.views.homeTitle, sub: strings.views.homeSub };
    if (activeView === "search") return { title: strings.views.searchTitle, sub: strings.views.searchSub };
    if (activeView === "snapshots") return { title: strings.views.snapshotsTitle, sub: strings.views.snapshotsSub };
    if (activeView === "history") return { title: strings.views.historyTitle, sub: strings.views.historySub };
    if (activeView === "audit") return { title: strings.views.auditTitle, sub: strings.views.auditSub };
    if (activeView === "app_settings") return { title: strings.views.appSettingsTitle, sub: strings.views.appSettingsSub };
    if (currentCategory && appState) {
      const cat = appState.categories.find((c) => c.category === currentCategory);
      if (cat) return { title: locCategoryTitle(cat), sub: locCategoryDescription(cat) };
    }
    return { title: "Rudderset", sub: tx("Windows 11 原生设置增强") };
  })();

  if (loadError && !appState) {
    return (
      <div style={{ display: "flex", alignItems: "center", justifyContent: "center", height: "100vh", padding: 24 }}>
        <div className="metric-card" style={{ maxWidth: 520, textAlign: "center", padding: 28 }}>
          <h2 style={{ marginBottom: 10 }}>{tx("无法连接到 Rudderset Rust 后端")}</h2>
          <p style={{ color: "var(--text-secondary)", fontSize: 13.5, marginBottom: 16 }}>
            {tx("错误详情：")}{txBackend(loadError ?? "")}{tx("。在浏览器预览模式下，请确保已启动")} <code>cargo run --bin new-settings-server</code>。
          </p>
          <button className="btn btn-primary" onClick={refreshAll}>{tx("重新连接")}</button>
        </div>
      </div>
    );
  }

  return (
    <div className="app-frame">
      <AppTitleBar
        viewName={pageTitle.title}
        maximized={maximized}
        language={language}
        onMinimize={() => void api.windowMinimize()}
        onToggleMaximize={() => {
          if (!isTauri()) return;
          api.windowToggleMaximize().then(setMaximized).catch(() => {});
        }}
        onClose={() => {
          if (isTauri()) {
            void api.windowRequestClose();
            return;
          }
          const pref = closeBehaviorRef.current;
          if (pref === "tray" || pref === "exit") {
            showToast(
              language === "en-US"
                ? "Close behavior applies in the Windows desktop app"
                : tx("关闭行为在 Windows 桌面端生效")
            );
            return;
          }
          setCloseDialogOpen(true);
        }}
      />
    <div className={density === "compact" ? "app-shell density-compact" : "app-shell"}>
      {/* Left Navigation Sidebar */}
      <aside className="sidebar">
        <div className="brand-header">
          <div className="brand-logo"><img className="brand-logo-img" src={appIcon} alt="" width={36} height={36} draggable={false} /></div>
          <div>
            <div className="brand-title">Rudderset</div>
          </div>
        </div>

        <button className="sidebar-search-btn" onClick={() => setPaletteOpen(true)}>
          <span style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <IconSearch size={15} />
            {strings.sidebar.searchPlaceholder}
          </span>
          <span className="kbd-chip">Ctrl K</span>
        </button>

        <nav className="sidebar-nav">
          <button className={`nav-item ${activeView === "home" ? "active" : ""}`} onClick={() => setActiveView("home")}>
            <IconHome size={16} /> <span>{strings.sidebar.overview}</span>
          </button>
          <button className={`nav-item ${activeView === "cat:integration_center" ? "active" : ""}`} onClick={() => setActiveView("cat:integration_center")}>
            <IconZap size={16} /> <span>{strings.sidebar.oneClickReplace}</span>
          </button>
          <button className={`nav-item ${activeView === "search" ? "active" : ""}`} onClick={() => setActiveView("search")}>
            <IconSearch size={16} /> <span>{strings.sidebar.globalSearch}</span>
          </button>

          <div className="nav-section-label">{strings.sidebar.win11Categories}</div>
          {appState?.categories
            .filter((c) => c.category !== "advanced_management" && c.category !== "integration_center")
            .map((cat) => (
              <button
                key={cat.id}
                className={`nav-item ${activeView === `cat:${cat.category}` ? "active" : ""}`}
                onClick={() => {
                  setActiveView(`cat:${cat.category}`);
                  setPrimarySubcategory(null);
                  setPrimaryFlat(false);
                  setFocusSettingId(null);
                }}
              >
                <CategoryIcon id={cat.id} size={16} />
                <span>{locCategoryTitle(cat)}</span>
                <span className="nav-count">{cat.total_count}</span>
              </button>
            ))}

          <div className="nav-section-label">{strings.sidebar.systemManagement}</div>
          <button
            className={`nav-item ${activeView === "cat:advanced_management" ? "active" : ""}`}
            onClick={() => setActiveView("cat:advanced_management")}
          >
            <CategoryIcon id="advanced_management" size={16} />
            <span>{strings.sidebar.advancedManagement}</span>
          </button>
          <button
            className={`nav-item ${activeView === "snapshots" ? "active" : ""}`}
            onClick={() => setActiveView("snapshots")}
          >
            <IconHistory size={16} />
            <span>{strings.sidebar.snapshots}</span>
            <span className="nav-count">{appState?.snapshot_count ?? 0}</span>
          </button>
          <button
            className={`nav-item ${activeView === "history" ? "active" : ""}`}
            onClick={() => setActiveView("history")}
          >
            <IconList size={16} />
            <span>{strings.sidebar.history}</span>
            <span className="nav-count">{operationHistory.length}</span>
          </button>
          <button
            className={`nav-item ${activeView === "audit" ? "active" : ""}`}
            onClick={() => setActiveView("audit")}
          >
            <IconFileText size={16} />
            <span>{strings.sidebar.audit}</span>
            <span className="nav-count">{appState?.audit_count ?? 0}</span>
          </button>

          <div className="nav-section-label">{strings.sidebar.appSection}</div>
          <button
            className={`nav-item ${activeView === "app_settings" ? "active" : ""}`}
            onClick={() => setActiveView("app_settings")}
          >
            <IconSettings size={16} />
            <span>{strings.sidebar.appSettings}</span>
          </button>
        </nav>

        <div className="sidebar-footer">
          <div className="mode-switch-card">
            <div>
              <div style={{ fontSize: 12.5, fontWeight: 600 }}>
                {appState?.mode === "ADVANCED" ? strings.sidebar.modeAdvanced : strings.sidebar.modeStandard}
              </div>
              <div style={{ fontSize: 11, color: "var(--text-muted)" }}>{strings.sidebar.modeHint}</div>
            </div>
            <button
              className={`fluent-toggle ${appState?.mode === "ADVANCED" ? "checked" : ""}`}
              aria-label={tx("切换标准或高级模式")}
              onClick={() =>
                handleSetMode(appState?.mode === "ADVANCED" ? "STANDARD" : "ADVANCED")
              }
            />
          </div>
        </div>
      </aside>

      {/* Main Content Workspace */}
      <main className="main-area">
        <header className="topbar">
          <div className="topbar-title-group">
            <h1>{pageTitle.title}</h1>
            <p title={pageTitle.sub}>{pageTitle.sub}</p>
          </div>
          <div className="topbar-actions">
            <span className={`env-pill ${appState?.provider_mode === "windows_native" ? "native" : "sandbox"}`}>
              ● {appState?.provider_mode === "windows_native" ? strings.topbar.envNative : strings.topbar.envSandbox}
            </span>
            {isRegularCategory && (
              <button
                className={splitView ? "btn btn-primary" : "btn"}
                onClick={() => {
                  setSplitView((prev) => {
                    const next = !prev;
                    if (next && currentCategory && (!secondaryCategory || secondaryCategory === currentCategory)) {
                      setSecondaryCategory(pickDefaultSplitCategory(currentCategory, regularCategories));
                    }
                    return next;
                  });
                }}
                title={tx("在同一窗口内并排对照两个设置分类")}
              >
                <span>{splitView ? strings.topbar.splitExit : strings.topbar.splitEnter}</span>
              </button>
            )}
            <button
              className="btn"
              onClick={() => setThemePref(theme === "dark" ? "light" : "dark")}
              title={
                themePref === "system"
                  ? tx("当前跟随系统，点击改为") + (theme === "dark" ? tx("浅色") : tx("深色"))
                  : tx("切换浅色/深色主题")
              }
            >
              {theme === "dark" ? <IconSun size={15} /> : <IconMoon size={15} />}
              <span>{theme === "dark" ? strings.topbar.themeLight : strings.topbar.themeDark}</span>
            </button>
            <div className={"appearance-menu" + (appearanceOpen ? " open" : "")}>
              <button
                className="btn"
                onClick={() => setAppearanceOpen((v) => !v)}
                title={tx("外观")}
                aria-expanded={appearanceOpen}
              >
                <span>{tx("外观")}</span>
              </button>
              {appearanceOpen && (
                <div className="appearance-popover" role="dialog" aria-label={tx("外观")}>
                  <div className="appearance-section-label">{tx("强调色")}</div>
                  <div className="accent-dots named">
                    {ACCENTS.map((a) => (
                      <button
                        key={a.id}
                        className={`accent-dot named ${accent === a.id ? "selected" : ""}`}
                        style={{ background: a.id === "windows" ? windowsAccent : a.color }}
                        title={tx(a.label)}
                        onClick={() => setAccent(a.id)}
                      >
                        <span className="accent-dot-label">{tx(a.label)}</span>
                      </button>
                    ))}
                  </div>
                  <div className="appearance-section-label">{tx("界面密度")}</div>
                  <div className="appearance-row">
                    <button
                      className={density === "standard" ? "btn btn-primary" : "btn"}
                      onClick={() => setDensity("standard")}
                    >
                      {strings.topbar.densityStandard}
                    </button>
                    <button
                      className={density === "compact" ? "btn btn-primary" : "btn"}
                      onClick={() => setDensity("compact")}
                    >
                      {strings.topbar.densityCompact}
                    </button>
                  </div>
                  <div className="appearance-section-label">{tx("材质")}</div>
                  <div className="appearance-row">
                    <button
                      className={material === "soft-glass" ? "btn btn-primary" : "btn"}
                      onClick={() => setMaterial("soft-glass")}
                    >
                      {tx("柔光玻璃")}
                    </button>
                    <button
                      className={material === "frosted" ? "btn btn-primary" : "btn"}
                      onClick={() => setMaterial("frosted")}
                    >
                      {tx("轻透磨砂")}
                    </button>
                  </div>
                  <button
                    className="btn"
                    style={{ width: "100%", marginTop: 8 }}
                    onClick={() => {
                      setupSnapshotRef.current = { theme: themePref, accent, density, material };
                      setSetupFirstRun(false);
                      setSetupOpen(true);
                      setAppearanceOpen(false);
                    }}
                  >
                    {strings.topbar.initialSetup}
                  </button>
                </div>
              )}
            </div>
          </div>
        </header>

        <div className="content-scroll">
          {appState && activeView === "home" && (
            <HomeDashboard
              appState={appState}
              overview={overview}
              quickSettings={quickSettings}
              recentHistory={operationHistory}
              onProposeChange={handleProposeChange}
              onOpenUri={handleOpenUri}
              onToggleFavorite={handleToggleFavorite}
              onNavigate={setActiveView}
              onOneClickReplace={handleOneClickReplace}
              onCreateSnapshot={() =>
                handleCreateSnapshot(
                  `${tx("快速快照 ")}${new Date().toLocaleTimeString()}`,
                  tx("从系统概览一键创建的配置快照")
                )
              }
            />
          )}

          {appState && activeView === "cat:integration_center" && (
            <IntegrationCenter
              status={appState.integration_status}
              details={allSettings.filter((d) => d.item.category === "integration_center")}
              onOneClickReplace={handleOneClickReplace}
              onProposeChange={handleProposeChange}
              onOpenUri={handleOpenUri}
              onToggleFavorite={handleToggleFavorite}
            />
          )}

          {appState && activeView === "cat:advanced_management" && (
            <AdvancedManagement
              appMode={appState.mode}
              overview={overview}
              advanced={advanced}
              advancedLoading={advancedLoading}
              advancedError={advancedError}
              onReloadAdvanced={() => setAdvancedReloadKey((k) => k + 1)}
              policyDetails={allSettings.filter((d) => d.item.category === "advanced_management")}
              onSwitchMode={handleSetMode}
              onProposeChange={handleProposeChange}
              onOpenUri={handleOpenUri}
              onToggleFavorite={handleToggleFavorite}
            />
          )}

          {appState && isRegularCategory && (
            <div className={splitView && effectiveSecondaryCategory ? "split-view-grid" : ""}>
              <div className={splitView ? "split-pane split-pane-primary" : "settings-list win11-category"}>
                {splitView && (
                  <div className="split-pane-header">
                    <span className="split-pane-badge">{tx("主分类")}</span>
                    <strong>{pageTitle.title}</strong>
                    <span className="settings-subcategory-count">{categorySettings.length}  {tx("项")}</span>
                  </div>
                )}
                {currentCategory && (
                  <CategoryBrowser
                    category={currentCategory}
                    categoryTitle={pageTitle.title}
                    settings={categorySettings}
                    selectedSubcategory={primarySubcategory}
                    showFlat={primaryFlat}
                    expandedSections={expandedSections}
                    focusSettingId={focusSettingId}
                    compact={splitView}
                    onSelectSubcategory={setPrimarySubcategory}
                    onToggleFlat={setPrimaryFlat}
                    onToggleSection={(key, expanded) =>
                      setExpandedSections((prev) => ({ ...prev, [key]: expanded }))
                    }
                    onProposeChange={handleProposeChange}
                    onOpenUri={handleOpenUri}
                    onToggleFavorite={handleToggleFavorite}
                    onQuickApply={handleQuickApply}
                    resolveStartupIcon={resolveStartupIcon}
                  />
                )}
              </div>

              {splitView && effectiveSecondaryCategory && (
                <div className="split-pane split-pane-secondary" data-split-pane="secondary">
                  <div className="split-pane-header">
                    <span className="split-pane-badge">{tx("并排对照")}</span>
                    <FluentSelect
                      className="fluent-select split-pane-select"
                      ariaLabel={tx("选择并排对照分类")}
                      value={effectiveSecondaryCategory}
                      onChange={(v) => setSecondaryCategory(v as SettingCategory)}
                      options={regularCategories.map((cat) => ({
                        value: cat.category,
                        label: locCategoryTitle(cat) + (isEnglishUi() ? " (" : "（") + cat.total_count + tx(" 项）"),
                      }))}
                    />
                    <button
                      type="button"
                      className="btn btn-sm"
                      onClick={() => setSplitView(false)}
                    >
                      {tx("关闭")}</button>
                  </div>
                  <CategoryBrowser
                    category={effectiveSecondaryCategory}
                    categoryTitle={
                      (() => { const c = regularCategories.find((c) => c.category === effectiveSecondaryCategory); return c ? locCategoryTitle(c) : undefined; })() ??
                      effectiveSecondaryCategory
                    }
                    settings={secondarySettings}
                    selectedSubcategory={secondarySubcategory}
                    showFlat={secondaryFlat}
                    expandedSections={expandedSections}
                    focusSettingId={null}
                    compact
                    onSelectSubcategory={setSecondarySubcategory}
                    onToggleFlat={setSecondaryFlat}
                    onToggleSection={(key, expanded) =>
                      setExpandedSections((prev) => ({ ...prev, [key]: expanded }))
                    }
                    onProposeChange={handleProposeChange}
                    onOpenUri={handleOpenUri}
                    onToggleFavorite={handleToggleFavorite}
                    onQuickApply={handleQuickApply}
                    resolveStartupIcon={resolveStartupIcon}
                  />
                </div>
              )}
            </div>
          )}

          {appState && activeView === "search" && (
            <GlobalSearchView
              searchHistory={appState.search_history}
              initialQuery={deepLinkSearchQuery}
              onNavigateSetting={navigateToSetting}
              advanced={appState.mode === "ADVANCED"}
            />
          )}

          {activeView === "snapshots" && (
            <SnapshotsView
              snapshots={snapshots}
              activeDiff={activeDiff}
              onCreateSnapshot={handleCreateSnapshot}
              onDiffSnapshot={handleDiffSnapshot}
              onPlanRestore={handlePlanRestore}
            />
          )}

          {activeView === "history" && (
            <OperationHistoryView
              entries={operationHistory}
              onRestore={async (id) => {
                await dispatchPlan(() => api.planRestoreFromHistory(id), "restore");
              }}
            />
          )}
          {activeView === "audit" && <AuditLogView logs={auditLogs} />}
          {activeView === "app_settings" && (
            <AppSettings
              themePref={themePref}
              accent={accent}
              material={material}
              density={density}
              closeBehavior={closeBehavior}
              fontFamily={fontFamily}
              fontScale={fontScale}
              language={language}
              windowsAccent={windowsAccent}
              onChangeTheme={setThemePref}
              onChangeAccent={setAccent}
              onChangeMaterial={setMaterial}
              onChangeDensity={setDensity}
              onChangeCloseBehavior={setCloseBehavior}
              onChangeFontFamily={setFontFamily}
              onChangeFontScale={setFontScale}
              onChangeLanguage={setLanguage}
              onOpenWizard={() => {
                setupSnapshotRef.current = { theme: themePref, accent, density, material };
                setSetupFirstRun(false);
                setSetupOpen(true);
              }}
              onResetPreferences={() => {
                const defaults = resetAppPreferences();
                setThemePref(defaults.theme);
                setAccent(defaults.accent);
                setMaterial(defaults.material);
                setDensity(defaults.density);
                setCloseBehavior(defaults.closeBehavior);
                setFontFamily(defaults.fontFamily);
                setFontScale(defaults.fontScale);
                setLanguage(defaults.language);
                showToast(getStrings(defaults.language).settings.resetDoneToast);
              }}
              onPreviewCloseDialog={() => setCloseDialogOpen(true)}
            />
          )}
        </div>
      </main>

      {pendingPlan && (
        <SafetyWorkflowModal
          plan={pendingPlan}
          result={execResult}
          executing={executing}
          onConfirm={handleConfirmPlan}
          onClose={() => {
            setPendingPlan(null);
            setExecResult(null);
          }}
        />
      )}

      <CommandPalette
        open={paletteOpen}
        searchHistory={appState?.search_history ?? []}
        onClose={() => setPaletteOpen(false)}
        onSelectSetting={navigateToSetting}
        advanced={appState?.mode === "ADVANCED"}
      />

      {setupOpen && (
        <SetupDialog
          firstRun={setupFirstRun}
          accents={ACCENTS.map((a) => ({ ...a, color: a.id === "windows" ? windowsAccent : a.color, label: tx(a.label) }))}
          initial={{ theme: themePref, accent, density, material, mode: appState?.mode ?? "STANDARD" }}
          onPreview={(c: SetupChoices) => {
            setThemePref(c.theme);
            setAccent(c.accent);
            setDensity(c.density);
            setMaterial(c.material);
          }}
          onCancel={() => {
            // Revert the live preview to what was active before reopening.
            const snap = setupSnapshotRef.current;
            if (snap) {
              setThemePref(snap.theme);
              setAccent(snap.accent);
              setDensity(snap.density);
              setMaterial(snap.material);
            }
            setSetupOpen(false);
          }}
          onFinish={async (c: SetupChoices) => {
            setThemePref(c.theme);
            setAccent(c.accent);
            setDensity(c.density);
            setMaterial(c.material);
            saveThemePreference(c.theme);
            saveAccent(c.accent);
            saveDensityMode(c.density);
            saveMaterialStyle(c.material);
            markSetupCompleted();
            setSetupOpen(false);
            try {
              await api.setAppMode(c.mode);
              await refreshAll();
            } catch (e) {
              showToast(`${tx("模式保存失败：")}${txBackend(e instanceof Error ? e.message : String(e))}`);
            }
          }}
        />
      )}

      {closeDialogOpen && (
        <CloseConfirmDialog
          language={language}
          onMinimizeToTray={(remember) => {
            if (remember) setCloseBehavior("tray");
            setCloseDialogOpen(false);
            if (isTauri()) {
              void api.hideToTray();
            } else {
              showToast(
                language === "en-US"
                  ? "Minimized to system tray (Windows desktop)"
                  : tx("已选择最小化到系统托盘（Windows 桌面端生效）")
              );
            }
          }}
          onQuitApp={(remember) => {
            if (remember) setCloseBehavior("exit");
            setCloseDialogOpen(false);
            if (isTauri()) {
              void api.exitApp();
            } else {
              showToast(
                language === "en-US"
                  ? "Quit Rudderset (Windows desktop)"
                  : tx("已选择彻底退出 Rudderset（Windows 桌面端生效）")
              );
            }
          }}
          onCancel={() => setCloseDialogOpen(false)}
        />
      )}

      {toast && (
        <div className="toast-banner">
          <span>{toast.msg}</span>
          {toast.undo && (
            <button type="button" className="btn btn-sm toast-undo-btn" onClick={() => {
              const fn = toast.undo;
              setToast(null);
              fn?.();
            }}>
              {tx("撤销")}
            </button>
          )}
        </div>
      )}
    </div>
    </div>
  );
};
