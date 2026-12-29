import { invoke } from "@tauri-apps/api/core";
import type {
  AdvancedSnapshot,
  AppMode,
  AppStateSnapshot,
  AuditEntry,
  OperationHistoryEntry,
  ImplementationStatus,
  OperationPlan,
  OperationResult,
  RiskLevel,
  SearchResponse,
  SettingCategory,
  SettingDetail,
  SettingValue,
  SnapshotDiff,
  SnapshotSummary,
  SystemOverview,
} from "../types";
import { tx } from "../locale";

const BRIDGE_BASE =
  (import.meta as unknown as { env?: Record<string, string> }).env?.VITE_BRIDGE_URL ||
  "http://127.0.0.1:14321";

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

const DEV_TOKEN: string =
  (import.meta as unknown as { env?: Record<string, string> }).env?.VITE_RUDDERSET_DEV_TOKEN ?? "";

async function httpJson<T>(path: string, options?: RequestInit): Promise<T> {
  const headers: Record<string, string> = { "Content-Type": "application/json" };
  if (DEV_TOKEN) {
    headers["Authorization"] = `Bearer ${DEV_TOKEN}`;
  }
  const res = await fetch(`${BRIDGE_BASE}${path}`, {
    ...options,
    headers: { ...headers, ...(options?.headers as Record<string, string> | undefined) },
  });
  const data = await res.json();
  if (!res.ok) {
    throw new Error(data.error || `HTTP ${res.status}`);
  }
  return data as T;
}

export const api = {
  setTrayLanguage(language: string): Promise<void> {
    if (!isTauri()) return Promise.resolve();
    return invoke("set_tray_language", { language });
  },
  getStartupDeepLink(): Promise<string | null> {
    return isTauri() ? invoke<string | null>("get_startup_deep_link") : Promise.resolve(null);
  },

  getAppState(): Promise<AppStateSnapshot> {
    return isTauri() ? invoke("get_app_state") : httpJson("/api/state");
  },

  getSystemOverview(): Promise<SystemOverview> {
    return isTauri() ? invoke("get_system_overview") : httpJson("/api/overview");
  },

  getAdvancedSnapshot(): Promise<AdvancedSnapshot> {
    return isTauri() ? invoke("get_advanced_snapshot") : httpJson("/api/advanced");
  },

  listSettings(category?: SettingCategory): Promise<SettingDetail[]> {
    if (isTauri()) {
      return invoke("list_settings_by_category", { category: category ?? null });
    }
    const qs = category ? `?category=${encodeURIComponent(category)}` : "";
    return httpJson(`/api/settings${qs}`);
  },

  getSettingDetail(settingId: string): Promise<SettingDetail> {
    if (isTauri()) {
      return invoke("get_setting_detail", { settingId });
    }
    return httpJson(`/api/settings/${encodeURIComponent(settingId)}`);
  },

  searchSettings(params: {
    text: string;
    category?: SettingCategory | null;
    status?: ImplementationStatus | null;
    max_risk?: RiskLevel | null;
    limit?: number;
  }): Promise<SearchResponse> {
    const query = {
      text: params.text,
      category: params.category ?? null,
      status: params.status ?? null,
      max_risk: params.max_risk ?? null,
      mode: "STANDARD",
      limit: params.limit ?? 50,
    };
    return isTauri()
      ? invoke("search_settings", { query })
      : httpJson("/api/search", { method: "POST", body: JSON.stringify(query) });
  },

  setAppMode(mode: AppMode): Promise<AppMode> {
    return isTauri()
      ? invoke("set_app_mode", { mode })
      : httpJson("/api/mode", { method: "POST", body: JSON.stringify({ mode }) });
  },

  toggleFavorite(settingId: string): Promise<boolean> {
    return isTauri()
      ? invoke("toggle_favorite", { settingId })
      : httpJson<{ is_favorite: boolean }>("/api/favorite", {
          method: "POST",
          body: JSON.stringify({ setting_id: settingId }),
        }).then((r) => r.is_favorite);
  },

  createOperationPlan(
    settingId: string,
    targetValue: SettingValue,
    simulateFailure = false
  ): Promise<OperationPlan> {
    return isTauri()
      ? invoke("create_operation_plan", {
          settingId,
          targetValue,
          simulateFailure,
        })
      : httpJson("/api/plan", {
          method: "POST",
          body: JSON.stringify({
            setting_id: settingId,
            target_value: targetValue,
            simulate_failure: simulateFailure,
          }),
        });
  },

  createOneClickIntegrationPlan(enableAll: boolean): Promise<OperationPlan> {
    return isTauri()
      ? invoke("create_one_click_integration_plan", { enableAll })
      : httpJson("/api/integration/one-click", {
          method: "POST",
          body: JSON.stringify({ enable_all: enableAll }),
        });
  },

  confirmAndExecutePlan(
    planId: string,
    userConfirmed: boolean,
    doubleConfirmInput?: string
  ): Promise<OperationResult> {
    return isTauri()
      ? invoke("confirm_and_execute_plan", {
          planId,
          userConfirmed,
          doubleConfirmInput: doubleConfirmInput ?? null,
        })
      : httpJson("/api/plan/confirm", {
          method: "POST",
          body: JSON.stringify({
            plan_id: planId,
            user_confirmed: userConfirmed,
            double_confirm_input: doubleConfirmInput ?? null,
          }),
        });
  },

  listSnapshots(): Promise<SnapshotSummary[]> {
    return isTauri() ? invoke("list_snapshots") : httpJson("/api/snapshots");
  },

  createManualSnapshot(name: string, description: string): Promise<SnapshotSummary> {
    return isTauri()
      ? invoke("create_manual_snapshot", { name, description })
      : httpJson("/api/snapshots", {
          method: "POST",
          body: JSON.stringify({ name, description }),
        });
  },

  diffSnapshot(snapshotId: string): Promise<SnapshotDiff> {
    return isTauri()
      ? invoke("diff_snapshot", { snapshotId })
      : httpJson(`/api/snapshots/diff?id=${encodeURIComponent(snapshotId)}`);
  },

  planSnapshotRestore(snapshotId: string, selectedIds?: string[]): Promise<OperationPlan> {
    return isTauri()
      ? invoke("plan_snapshot_restore", { snapshotId, selectedIds: selectedIds ?? null })
      : httpJson("/api/snapshots/restore-plan", {
          method: "POST",
          body: JSON.stringify({
            snapshot_id: snapshotId,
            selected_ids: selectedIds ?? null,
          }),
        });
  },

  listAuditLogs(limit = 100): Promise<AuditEntry[]> {
    return isTauri() ? invoke("list_audit_logs", { limit }) : httpJson("/api/audit");
  },

  listOperationHistory(limit = 200): Promise<OperationHistoryEntry[]> {
    return isTauri()
      ? invoke("list_operation_history", { limit })
      : httpJson("/api/history");
  },

  planRestoreFromHistory(historyId: string): Promise<OperationPlan> {
    return isTauri()
      ? invoke("plan_restore_from_history", { historyId })
      : httpJson("/api/history/restore-plan", {
          method: "POST",
          body: JSON.stringify({ history_id: historyId }),
        });
  },

  openSettingsUri(uri: string): Promise<string> {
    return isTauri()
      ? invoke("open_settings_uri", { uri })
      : httpJson("/api/open-uri", {
          method: "POST",
          body: JSON.stringify({ uri }),
        });
  },

  async hideToTray(): Promise<void> {
    if (isTauri()) {
      await invoke("app_hide_to_tray");
    }
  },

  async exitApp(): Promise<void> {
    if (isTauri()) {
      await invoke("app_exit");
    }
  },

  isDesktopApp(): boolean {
    return isTauri();
  },

  /** Download a Rudderset Setup asset (validated in Rust) to the temp update folder. */
  async downloadAppUpdate(url: string, expectedSize?: number): Promise<string> {
    if (!isTauri()) {
      throw new Error(tx("应用内下载更新仅在 Rudderset 桌面程序中可用"));
    }
    return invoke<string>("download_app_update", { url, expectedSize: expectedSize ?? null });
  },

  /** Launch the downloaded installer after Rudderset exits. */
  async installAppUpdate(path: string): Promise<void> {
    if (!isTauri()) {
      throw new Error(tx("应用内安装更新仅在 Rudderset 桌面程序中可用"));
    }
    await invoke("install_app_update", { path });
  },

  async launchAppUninstaller(): Promise<string> {
    if (!isTauri()) {
      throw new Error(tx("卸载程序仅在 Rudderset 桌面程序中可用"));
    }
    return invoke<string>("launch_app_uninstaller");
  },

  async openExternalUrl(url: string): Promise<void> {
    if (isTauri()) {
      await invoke("open_external_url", { url });
      return;
    }
    if (typeof window !== "undefined") {
      window.open(url, "_blank", "noopener,noreferrer");
    }
  },

  /** Windows light/dark mode + accent color. Outside Tauri (browser preview) falls back to prefers-color-scheme. */
  async getWindowsThemeInfo(): Promise<{ mode: "light" | "dark"; accentHex: string; source: string }> {
    if (isTauri()) {
      try {
        return await invoke("get_windows_theme_info");
      } catch {
        // fall through to browser fallback
      }
    }
    let dark = false;
    try {
      dark = typeof window !== "undefined" && typeof window.matchMedia === "function"
        ? window.matchMedia("(prefers-color-scheme: dark)").matches
        : false;
    } catch {
      dark = false;
    }
    return { mode: dark ? "dark" : "light", accentHex: "#0067c0", source: "fallback" };
  },

  
  /** Extract a small shell icon for an exe/lnk command line. Desktop-only. */
  async getShellFileIcon(command: string): Promise<string | null> {
    if (!isTauri()) return null;
    try {
      const b64 = await invoke<string | null>("get_shell_file_icon", { command });
      if (!b64) return null;
      return b64.startsWith("data:") ? b64 : `data:image/bmp;base64,${b64}`;
    } catch {
      return null;
    }
  },

  async setTrayTheme(mode: "light" | "dark"): Promise<void> {
    if (!isTauri()) return;
    try {
      await invoke("set_tray_theme", { mode });
    } catch {
      // optional on older builds
    }
  },

async windowMinimize(): Promise<void> {
    if (isTauri()) await invoke("window_minimize").catch(() => {});
  },

  async windowToggleMaximize(): Promise<boolean> {
    if (!isTauri()) return false;
    try {
      return await invoke<boolean>("window_toggle_maximize");
    } catch {
      return false;
    }
  },

  async windowIsMaximized(): Promise<boolean> {
    if (!isTauri()) return false;
    try {
      return await invoke<boolean>("window_is_maximized");
    } catch {
      return false;
    }
  },

  async windowStartDragging(): Promise<void> {
    if (isTauri()) await invoke("window_start_dragging").catch(() => {});
  },

  /** Title-bar close button: routed through the same close-to-tray / exit flow as the OS close. */
  async windowRequestClose(): Promise<void> {
    if (isTauri()) await invoke("window_request_close").catch(() => {});
  },
};
