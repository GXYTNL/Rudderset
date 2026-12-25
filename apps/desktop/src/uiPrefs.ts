import type {
  CategorySummary,
  ImplementationStatus,
  PermissionScope,
  OperationHistoryEntry,
  SettingCategory,
  SettingDetail,
  SettingValue,
} from "./types";

export type DensityMode = "standard" | "compact";
export type HistoryFilterStatus = "all" | "restorable" | "rolled_back" | "failed";

export const DENSITY_STORAGE_KEY = "rudderset.density";

export interface StorageLike {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

export function loadDensityMode(storage?: StorageLike | null): DensityMode {
  try {
    const s = storage ?? (typeof window !== "undefined" ? window.localStorage : null);
    const raw = s?.getItem(DENSITY_STORAGE_KEY);
    return raw === "compact" ? "compact" : "standard";
  } catch {
    return "standard";
  }
}

export function saveDensityMode(mode: DensityMode, storage?: StorageLike | null): void {
  try {
    const s = storage ?? (typeof window !== "undefined" ? window.localStorage : null);
    s?.setItem(DENSITY_STORAGE_KEY, mode);
  } catch {
    // ignore storage quota / private-mode errors
  }
}

export function isRegularSettingCategory(cat: SettingCategory | null): cat is SettingCategory {
  return Boolean(cat && cat !== "integration_center" && cat !== "advanced_management");
}

export function pickDefaultSplitCategory(
  primary: SettingCategory,
  categories: CategorySummary[]
): SettingCategory | null {
  const regular = categories.filter((c) => isRegularSettingCategory(c.category));
  const other = regular.find((c) => c.category !== primary);
  return other ? other.category : regular[0]?.category ?? null;
}

export function groupSettingsBySubcategory(
  settings: SettingDetail[]
): Array<[string, SettingDetail[]]> {
  const groups = new Map<string, SettingDetail[]>();
  for (const detail of settings) {
    const key = detail.item.subcategory_zh || "其他";
    const list = groups.get(key) ?? [];
    list.push(detail);
    groups.set(key, list);
  }
  return Array.from(groups.entries());
}

export function formatHistoryValue(v: SettingValue): string {
  if (!v || typeof v !== "object") return String(v);
  if ("type" in v) {
    const t = (v as { type: string; value?: unknown }).type;
    const val = (v as { type: string; value?: unknown }).value;
    if (t === "bool") return val ? "开启" : "关闭";
    if (t === "none") return "未设置";
    return String(val ?? "");
  }
  return JSON.stringify(v);
}

export interface HistoryFilterOptions {
  query: string;
  onlyRestorable: boolean;
  status?: HistoryFilterStatus;
}

export function isEntryRestorable(e: OperationHistoryEntry): boolean {
  return e.restore_available !== false && e.success && !e.rolled_back;
}

export function filterOperationHistory(
  entries: OperationHistoryEntry[],
  opts: HistoryFilterOptions
): OperationHistoryEntry[] {
  const q = opts.query.trim().toLowerCase();
  const status = opts.status ?? "all";
  return entries.filter((e) => {
    if (opts.onlyRestorable && !isEntryRestorable(e)) return false;
    if (status === "restorable" && !isEntryRestorable(e)) return false;
    if (status === "rolled_back" && !e.rolled_back) return false;
    if (status === "failed" && e.success) return false;
    if (!q) return true;
    const hay = [
      e.title_zh,
      e.setting_id,
      e.details_zh,
      formatHistoryValue(e.previous_value),
      formatHistoryValue(e.new_value),
    ]
      .join(" ")
      .toLowerCase();
    return hay.includes(q);
  });
}

export function statusBadgeMeta(status: ImplementationStatus): { label: string; cls: string } {
  switch (status) {
    case "NATIVE":
      return { label: "NATIVE 原生", cls: "badge-native" };
    case "MANAGED":
      return { label: "MANAGED 受控", cls: "badge-managed" };
    case "URI":
      return { label: "URI 跳转", cls: "badge-uri" };
    case "APP_PREFERENCE":
      return { label: "APP 偏好", cls: "badge-apppref" };
    case "READ_ONLY":
      return { label: "READ ONLY 只读", cls: "badge-readonly" };
    default:
      return { label: status, cls: "badge-readonly" };
  }
}

export function needsAdminPermission(scope: PermissionScope | string | undefined): boolean {
  return scope === "ADMIN";
}

// ---- Appearance & first-run setup persistence (localStorage) ----

export type ThemePreference = "light" | "dark" | "system";
export type ResolvedTheme = "light" | "dark";

export const THEME_STORAGE_KEY = "rudderset.theme";
export const ACCENT_STORAGE_KEY = "rudderset.accent";
export const SETUP_COMPLETED_KEY = "rudderset.setupCompleted";
export const ACCENT_IDS = ["blue", "emerald", "violet", "coral", "amber"] as const;
export type AccentId = (typeof ACCENT_IDS)[number];

function resolveStorage(storage?: StorageLike | null): StorageLike | null {
  try {
    return storage ?? (typeof window !== "undefined" ? window.localStorage : null);
  } catch {
    return null;
  }
}

function readKey(key: string, storage?: StorageLike | null): string | null {
  try {
    return resolveStorage(storage)?.getItem(key) ?? null;
  } catch {
    return null;
  }
}

function writeKey(key: string, value: string, storage?: StorageLike | null): void {
  try {
    resolveStorage(storage)?.setItem(key, value);
  } catch {
    // ignore storage quota / private-mode errors
  }
}

export function loadThemePreference(storage?: StorageLike | null): ThemePreference {
  const raw = readKey(THEME_STORAGE_KEY, storage);
  return raw === "light" || raw === "dark" || raw === "system" ? raw : "dark";
}

export function saveThemePreference(theme: ThemePreference, storage?: StorageLike | null): void {
  writeKey(THEME_STORAGE_KEY, theme, storage);
}

export function loadAccent(storage?: StorageLike | null): AccentId {
  const raw = readKey(ACCENT_STORAGE_KEY, storage);
  return (ACCENT_IDS as readonly string[]).includes(raw ?? "") ? (raw as AccentId) : "blue";
}

export function saveAccent(accent: string, storage?: StorageLike | null): void {
  if ((ACCENT_IDS as readonly string[]).includes(accent)) {
    writeKey(ACCENT_STORAGE_KEY, accent, storage);
  }
}

/** True until the user finishes (or explicitly skips) the first-run setup dialog. */
export function isFirstRun(storage?: StorageLike | null): boolean {
  return readKey(SETUP_COMPLETED_KEY, storage) !== "1";
}

export function markSetupCompleted(storage?: StorageLike | null): void {
  writeKey(SETUP_COMPLETED_KEY, "1", storage);
}

export function systemPrefersDark(): boolean {
  try {
    return typeof window !== "undefined" && typeof window.matchMedia === "function"
      ? window.matchMedia("(prefers-color-scheme: dark)").matches
      : true;
  } catch {
    return true;
  }
}

export function resolveTheme(pref: ThemePreference, prefersDark: boolean): ResolvedTheme {
  if (pref === "system") return prefersDark ? "dark" : "light";
  return pref;
}

// ---- Material style (HyperOS 材质风格): 柔光玻璃 / 轻透磨砂 ----

export type MaterialStyle = "soft-glass" | "frosted";
export const MATERIAL_STORAGE_KEY = "rudderset.material";
export const MATERIAL_STYLES = ["soft-glass", "frosted"] as const;

export function loadMaterialStyle(storage?: StorageLike | null): MaterialStyle {
  return readKey(MATERIAL_STORAGE_KEY, storage) === "frosted" ? "frosted" : "soft-glass";
}

export function saveMaterialStyle(style: MaterialStyle, storage?: StorageLike | null): void {
  writeKey(MATERIAL_STORAGE_KEY, style === "frosted" ? "frosted" : "soft-glass", storage);
}
