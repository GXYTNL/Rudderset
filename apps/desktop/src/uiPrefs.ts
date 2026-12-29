import { summarizeForDisplay } from "./wireSummary";
import type {
  CategorySummary,
  ImplementationStatus,
  PermissionScope,
  OperationHistoryEntry,
  SettingCategory,
  SettingDetail,
  SettingValue,
} from "./types";
import { isPlaceholderRead } from "./types";
import { tx, txValue } from "./locale";
import { labelWireValue } from "./valueLabels";
import { wifiActionLabel } from "./wifiDisplay";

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


/** Windows 11-like order for System hub cards. Unknown names keep catalog order after these. */
export const SYSTEM_SUBCATEGORY_ORDER = [
  "显示",
  "声音",
  "通知",
  "专注",
  "电源和电池",
  "存储",
  "多任务处理",
  "激活",
  "疑难解答",
  "恢复",
  "投影到此电脑",
  "远程桌面",
  "剪贴板",
  "附近共享",
  "开发者选项",
  "系统信息",
  "关于",
  "关于 / 高级系统设置",
];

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
  const entries = Array.from(groups.entries());
  const isSystem = settings.some((d) => d.item.category === "system");
  if (!isSystem) return entries;
  const rank = new Map(SYSTEM_SUBCATEGORY_ORDER.map((name, i) => [name, i]));
  return entries.sort((a, b) => {
    const ra = rank.has(a[0]) ? (rank.get(a[0]) as number) : 1000;
    const rb = rank.has(b[0]) ? (rank.get(b[0]) as number) : 1000;
    if (ra !== rb) return ra - rb;
    return 0;
  });
}

export function formatHistoryChangeValue(v: SettingValue, settingId: string, position: "before" | "after"): string {
  if (settingId === "network.wifi_uri" && v && "type" in v && v.type === "string" && position === "after") {
    const action = wifiActionLabel(v.value);
    if (action !== null) return action;
  }
  return formatHistoryValue(v);
}

export function formatHistoryValue(v: SettingValue): string {
  if (!v || typeof v !== "object") return String(v);
  if ("type" in v) {
    const t = (v as { type: string; value?: unknown }).type;
    const val = (v as { type: string; value?: unknown }).value;
    if (t === "bool") return val ? tx("开启") : tx("关闭");
    if (t === "none") return tx("未设置");
    if (t === "string") {
      const raw = String(val ?? "");
      if (isPlaceholderRead(raw)) return tx("尚未读取");
      const summary = summarizeForDisplay(raw);
      if (summary !== null) return summary;
      const labeled = labelWireValue(raw);
      if (labeled !== raw) return labeled;
      return txValue(raw);
    }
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
      return { label: tx("NATIVE 原生"), cls: "badge-native" };
    case "MANAGED":
      return { label: tx("MANAGED 受控"), cls: "badge-managed" };
    case "URI":
      return { label: tx("URI 跳转"), cls: "badge-uri" };
    case "APP_PREFERENCE":
      return { label: tx("APP 偏好"), cls: "badge-apppref" };
    case "READ_ONLY":
      return { label: tx("READ ONLY 只读"), cls: "badge-readonly" };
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
export const ACCENT_IDS = ["windows", "blue", "emerald", "violet", "coral", "amber"] as const;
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
  return raw === "light" || raw === "dark" || raw === "system" ? raw : "system";
}

export function saveThemePreference(theme: ThemePreference, storage?: StorageLike | null): void {
  writeKey(THEME_STORAGE_KEY, theme, storage);
}

export function loadAccent(storage?: StorageLike | null): AccentId {
  const raw = readKey(ACCENT_STORAGE_KEY, storage);
  return (ACCENT_IDS as readonly string[]).includes(raw ?? "") ? (raw as AccentId) : "windows";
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

// ---- App behavior, font, scale & language preferences ----

export type CloseBehavior = "ask" | "tray" | "exit";
export const CLOSE_BEHAVIOR_STORAGE_KEY = "rudderset.closeBehavior";
export const CLOSE_BEHAVIORS = ["ask", "tray", "exit"] as const;

export function loadCloseBehavior(storage?: StorageLike | null): CloseBehavior {
  const raw = readKey(CLOSE_BEHAVIOR_STORAGE_KEY, storage);
  return raw === "tray" || raw === "exit" || raw === "ask" ? raw : "ask";
}

export function saveCloseBehavior(behavior: CloseBehavior, storage?: StorageLike | null): void {
  if ((CLOSE_BEHAVIORS as readonly string[]).includes(behavior)) {
    writeKey(CLOSE_BEHAVIOR_STORAGE_KEY, behavior, storage);
  }
}

export type FontFamilyId = "system" | "yahei" | "sans" | "mono";
export const FONT_FAMILY_STORAGE_KEY = "rudderset.fontFamily";
export const FONT_FAMILY_IDS = ["system", "yahei", "sans", "mono"] as const;

export const FONT_STACKS: Record<FontFamilyId, string> = {
  system:
    '"Segoe UI Variable", "Segoe UI", "Microsoft YaHei UI", "PingFang SC", system-ui, -apple-system, sans-serif',
  yahei: '"Microsoft YaHei UI", "Microsoft YaHei", "Segoe UI", system-ui, sans-serif',
  sans: '"Inter", "Noto Sans SC", "PingFang SC", "Helvetica Neue", Arial, sans-serif',
  mono: '"Cascadia Code", "JetBrains Mono", "Consolas", ui-monospace, SFMono-Regular, monospace',
};

export function loadFontFamily(storage?: StorageLike | null): FontFamilyId {
  const raw = readKey(FONT_FAMILY_STORAGE_KEY, storage);
  return (FONT_FAMILY_IDS as readonly string[]).includes(raw ?? "")
    ? (raw as FontFamilyId)
    : "system";
}

export function saveFontFamily(font: FontFamilyId, storage?: StorageLike | null): void {
  if ((FONT_FAMILY_IDS as readonly string[]).includes(font)) {
    writeKey(FONT_FAMILY_STORAGE_KEY, font, storage);
  }
}

export function resolveFontStack(font: FontFamilyId): string {
  return FONT_STACKS[font] ?? FONT_STACKS.system;
}

export type FontScale = 90 | 100 | 110 | 120;
export const FONT_SCALE_STORAGE_KEY = "rudderset.fontScale";
export const FONT_SCALES = [90, 100, 110, 120] as const;

export function loadFontScale(storage?: StorageLike | null): FontScale {
  const raw = Number(readKey(FONT_SCALE_STORAGE_KEY, storage));
  return (FONT_SCALES as readonly number[]).includes(raw) ? (raw as FontScale) : 100;
}

export function saveFontScale(scale: FontScale, storage?: StorageLike | null): void {
  if ((FONT_SCALES as readonly number[]).includes(scale)) {
    writeKey(FONT_SCALE_STORAGE_KEY, String(scale), storage);
  }
}

export type AppLanguage = "zh-CN" | "en-US";
export const LANGUAGE_STORAGE_KEY = "rudderset.language";
export const APP_LANGUAGES = ["zh-CN", "en-US"] as const;

export function loadLanguage(storage?: StorageLike | null): AppLanguage {
  const raw = readKey(LANGUAGE_STORAGE_KEY, storage);
  return raw === "en-US" ? "en-US" : "zh-CN";
}

export function saveLanguage(lang: AppLanguage, storage?: StorageLike | null): void {
  writeKey(LANGUAGE_STORAGE_KEY, lang === "en-US" ? "en-US" : "zh-CN", storage);
}

export interface DefaultAppPrefs {
  theme: ThemePreference;
  accent: AccentId;
  material: MaterialStyle;
  density: DensityMode;
  closeBehavior: CloseBehavior;
  fontFamily: FontFamilyId;
  fontScale: FontScale;
  language: AppLanguage;
}

export const DEFAULT_APP_PREFS: DefaultAppPrefs = {
  theme: "system",
  accent: "windows",
  material: "soft-glass",
  density: "standard",
  closeBehavior: "ask",
  fontFamily: "system",
  fontScale: 100,
  language: "zh-CN",
};

export function resetAppPreferences(storage?: StorageLike | null): DefaultAppPrefs {
  saveThemePreference(DEFAULT_APP_PREFS.theme, storage);
  saveAccent(DEFAULT_APP_PREFS.accent, storage);
  saveMaterialStyle(DEFAULT_APP_PREFS.material, storage);
  saveDensityMode(DEFAULT_APP_PREFS.density, storage);
  saveCloseBehavior(DEFAULT_APP_PREFS.closeBehavior, storage);
  saveFontFamily(DEFAULT_APP_PREFS.fontFamily, storage);
  saveFontScale(DEFAULT_APP_PREFS.fontScale, storage);
  saveLanguage(DEFAULT_APP_PREFS.language, storage);
  return { ...DEFAULT_APP_PREFS };
}

/** Compare two semver-like strings (e.g. "0.1.0" vs "v0.2.0"). Returns -1 if a < b, 0 if equal, 1 if a > b. */
export function compareVersions(a: string, b: string): -1 | 0 | 1 {
  const parse = (v: string) =>
    v
      .trim()
      .replace(/^v/i, "")
      .split("-")[0]
      .split(".")
      .map((n) => {
        const parsed = parseInt(n, 10);
        return Number.isFinite(parsed) ? parsed : 0;
      });
  const pa = parse(a);
  const pb = parse(b);
  const len = Math.max(pa.length, pb.length, 3);
  for (let i = 0; i < len; i++) {
    const va = pa[i] ?? 0;
    const vb = pb[i] ?? 0;
    if (va < vb) return -1;
    if (va > vb) return 1;
  }
  return 0;
}

// ---- Windows theme & accent color (跟随 Windows) ----

export interface WindowsThemeInfo {
  mode: ResolvedTheme;
  accentHex: string;
  source: string;
}

export const FALLBACK_WINDOWS_ACCENT = "#0067c0";

export function normalizeHex(hex: string | null | undefined, fallback = FALLBACK_WINDOWS_ACCENT): string {
  const raw = (hex ?? "").trim().replace(/^#/, "");
  if (/^[0-9a-fA-F]{6}$/.test(raw)) return "#" + raw.toLowerCase();
  if (/^[0-9a-fA-F]{3}$/.test(raw)) return "#" + raw.split("").map((c) => c + c).join("").toLowerCase();
  return fallback;
}

export function hexToRgb(hex: string): [number, number, number] {
  const h = normalizeHex(hex).slice(1);
  return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4, 6), 16)];
}

function rgbToHex([r, g, b]: [number, number, number]): string {
  return "#" + [r, g, b].map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, "0")).join("");
}

function mix(a: [number, number, number], b: [number, number, number], t: number): [number, number, number] {
  return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
}

function luminance([r, g, b]: [number, number, number]): number {
  const f = (c: number) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b);
}

export function contrastRatio(a: [number, number, number], b: [number, number, number]): number {
  const la = luminance(a);
  const lb = luminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

export interface AccentTokens {
  accent: string;
  strong: string;
  text: string;
  rgb: string;
}

/**
 * Derive accent tokens from an arbitrary Windows accent color.
 * Light mode darkens pale accents until white label text reaches WCAG AA (4.5:1);
 * dark mode lightens very dark accents so they stay visible on dark glass.
 */
export function deriveAccentTokens(hex: string, theme: ResolvedTheme): AccentTokens {
  let rgb = hexToRgb(hex);
  const white: [number, number, number] = [255, 255, 255];
  const black: [number, number, number] = [0, 0, 0];
  if (theme === "light") {
    let guard = 0;
    while (contrastRatio(rgb, white) < 4.6 && guard++ < 40) rgb = mix(rgb, black, 0.06);
    const strong = mix(rgb, black, 0.18);
    return { accent: rgbToHex(rgb), strong: rgbToHex(strong), text: "#ffffff", rgb: rgb.map(Math.round).join(", ") };
  }
  let guard = 0;
  while (contrastRatio(rgb, [24, 26, 31]) < 3 && guard++ < 40) rgb = mix(rgb, white, 0.08);
  const darkText: [number, number, number] = [8, 16, 26];
  const text = contrastRatio(rgb, white) >= contrastRatio(rgb, darkText) && contrastRatio(rgb, white) >= 4.5
    ? "#ffffff"
    : rgbToHex(darkText);
  const strong = mix(rgb, black, 0.22);
  return { accent: rgbToHex(rgb), strong: rgbToHex(strong), text, rgb: rgb.map(Math.round).join(", ") };
}

export const ACCENT_TOKEN_PROPS = [
  "--accent",
  "--accent-strong",
  "--accent-soft",
  "--accent-border",
  "--accent-text",
  "--accent-glow",
  "--accent-rgb",
] as const;

/** Apply (or clear) inline accent tokens for the "跟随 Windows" accent. */
export function applyWindowsAccent(root: HTMLElement, hex: string | null, theme: ResolvedTheme): void {
  if (!hex) {
    for (const prop of ACCENT_TOKEN_PROPS) root.style.removeProperty(prop);
    return;
  }
  const t = deriveAccentTokens(hex, theme);
  root.style.setProperty("--accent", t.accent);
  root.style.setProperty("--accent-strong", t.strong);
  root.style.setProperty("--accent-soft", `rgba(${t.rgb}, ${theme === "light" ? 0.12 : 0.15})`);
  root.style.setProperty("--accent-border", `rgba(${t.rgb}, 0.36)`);
  root.style.setProperty("--accent-text", t.text);
  root.style.setProperty("--accent-glow", `rgba(${t.rgb}, ${theme === "light" ? 0.26 : 0.38})`);
  root.style.setProperty("--accent-rgb", t.rgb);
}
