import type { AppLanguage } from "./uiPrefs";
import { EN_UI } from "./locales/enUi";
import { humanizeDescription } from "./userFacingText";
import { EN_BACKEND, EN_BACKEND_PATTERNS } from "./locales/enBackend";
import { EN_NOTES } from "./locales/enNotes";
import { EN_BACKEND_MESSAGES, EN_BACKEND_MESSAGE_PATTERNS } from "./locales/enBackendMessages";

let current: AppLanguage = "zh-CN";

/** Set the active UI language. Called by App during render so children see the new value. */
export function setUiLanguage(lang: AppLanguage): void {
  current = lang;
}

export function getUiLanguage(): AppLanguage {
  return current;
}

export function isEnglishUi(): boolean {
  return current === "en-US";
}

const HAN = /[\u3400-\u9fff\uf900-\ufaff]/;

export function hasChinese(text: string | null | undefined): boolean {
  return !!text && HAN.test(text);
}

/**
 * Translate a UI literal. In Simplified Chinese mode the text is returned unchanged.
 * In English mode an exact dictionary hit wins; otherwise backend message patterns are tried.
 */
export function tx(text: string): string {
  if (current !== "en-US") return text;
  const hit = EN_UI[text];
  if (hit !== undefined) return hit;
  return txBackend(text);
}

/** Translate backend-provided Chinese text (history details, warnings, statuses). */

function matchGeneratedBackend(text: string): string | null {
  for (const [re, parts] of EN_BACKEND_MESSAGE_PATTERNS) {
    const m = re.exec(text);
    if (!m) continue;
    let out = parts[0] ?? "";
    for (let i = 1; i < parts.length; i++) out += (m[i] ?? "") + parts[i];
    return out;
  }
  return null;
}

export function txBackend(text: string): string {
  if (current !== "en-US" || !text) return text;
  const exact = EN_BACKEND[text] ?? EN_NOTES[text] ?? EN_BACKEND_MESSAGES[text] ?? EN_UI[text];
  if (exact !== undefined) return localizeQuotedTitles(exact);
  const direct = translateBackendCore(text);
  if (direct !== text) return localizeQuotedTitles(direct);
  for (const [re, fn] of EN_BACKEND_PATTERNS) {
    const m = re.exec(text);
    if (m) return fn(m);
  }
  const generated = matchGeneratedBackend(text);
  if (generated !== null) return localizeQuotedTitles(generated);
  // Composite messages joined by separators: translate each part when possible.
  for (const sep of ["；", "; ", " · ", "，"]) {
    if (text.includes(sep)) {
      const parts = text.split(sep);
      const translated = parts.map((p) => {
        const t = p.trim();
        if (!hasChinese(t)) return p;
        const e = EN_BACKEND[t] ?? EN_NOTES[t] ?? EN_UI[t];
        if (e !== undefined) return e;
        for (const [re, fn] of EN_BACKEND_PATTERNS) {
          const m = re.exec(t);
          if (m) return fn(m);
        }
        return p;
      });
      if (translated.some((p, i) => p !== parts[i])) {
        return translated.join(sep === "；" || sep === "，" ? "; " : sep);
      }
    }
  }
  return text;
}

/** Translate only when the dictionary knows the text; otherwise return the input. */
export function txValue(text: string): string {
  if (current !== "en-US" || !hasChinese(text)) return text;
  if (/^yyyy'年'M'月'd'日'(, dddd)?$/.test(text)) {
    return text.includes("dddd") ? "Chinese long date with weekday" : "Chinese long date (year, month, day)";
  }
  return txBackend(text);
}

import {
  EN_DESCRIPTIONS,
  EN_CATEGORY_DESCRIPTIONS,
  EN_SECTION_TITLES,
  EN_CONTROL_TEXT,
  EN_SOURCE_HINTS,
} from "./locales/enCatalog";

interface TitledItem {
  title_zh: string;
  title_en: string;
}

export function locTitle(item: TitledItem): string {
  return current === "en-US" && item.title_en ? item.title_en : item.title_zh;
}

export function locSubcategory(item: { subcategory_zh: string; subcategory_en: string }): string {
  if (current !== "en-US") return item.subcategory_zh;
  return item.subcategory_en || tx(item.subcategory_zh);
}

/** Subcategory card names are grouped by the Chinese name; translate for display only. */
const subEnByZh = new Map<string, string>();
export function rememberSubcategories(items: Array<{ item: { subcategory_zh: string; subcategory_en: string } }>): void {
  for (const d of items) {
    if (d.item.subcategory_zh && d.item.subcategory_en && !subEnByZh.has(d.item.subcategory_zh)) {
      subEnByZh.set(d.item.subcategory_zh, d.item.subcategory_en);
    }
  }
}
export function locSubcategoryName(zh: string): string {
  if (current !== "en-US") return zh;
  if (zh === "其他") return "Other";
  return subEnByZh.get(zh) ?? zh;
}

const titleEnById = new Map<string, string>();
const titleEnByZh = new Map<string, string>();
export function rememberTitles(items: Array<{ item: { id: string; title_zh: string; title_en: string } }>): void {
  for (const d of items) {
    if (!d.item.title_en) continue;
    titleEnById.set(d.item.id, d.item.title_en);
    if (!titleEnByZh.has(d.item.title_zh)) titleEnByZh.set(d.item.title_zh, d.item.title_en);
  }
}
/** History / snapshot rows carry setting_id and the Chinese title. */
export function locTitleById(settingId: string | null | undefined, titleZh: string): string {
  if (current !== "en-US") return titleZh;
  return (settingId && titleEnById.get(settingId)) || titleEnByZh.get(titleZh) || txBackend(titleZh);
}

export function locDescription(item: { id: string; description_zh: string }): string {
  if (current !== "en-US") return item.description_zh;
  return EN_DESCRIPTIONS[item.id] ?? item.description_zh;
}

export function locCategoryTitle(cat: { title_zh: string; title_en: string }): string {
  return current === "en-US" && cat.title_en ? cat.title_en : cat.title_zh;
}

export function locCategoryDescription(cat: { id: string; description_zh: string }): string {
  if (current !== "en-US") return cat.description_zh;
  return EN_CATEGORY_DESCRIPTIONS[cat.id] ?? cat.description_zh;
}

export function locSectionTitle(title: string): string {
  if (current !== "en-US") return title;
  return EN_SECTION_TITLES[title] ?? title;
}

export function locControlText(text: string): string {
  if (current !== "en-US" || !text) return text;
  return EN_CONTROL_TEXT[text] ?? EN_UI[text] ?? text;
}

export function locSourceHint(text: string): string {
  if (current !== "en-US") return text;
  return EN_SOURCE_HINTS[text] ?? txBackend(text);
}

export function locOptionLabel(opt: { label_zh: string; label_en: string; value: string }): string {
  if (current !== "en-US") return opt.label_zh;
  if (opt.label_en && !hasChinese(opt.label_en)) return opt.label_en;
  // Date format patterns that embed Chinese literal characters. The stored
  // pattern is unchanged; only the displayed label is described in English.
  const pattern = opt.value || opt.label_en;
  if (/[年月日]/.test(pattern)) {
    return pattern.includes("dddd") ? "Chinese long date with weekday" : "Chinese long date (year, month, day)";
  }
  if (pattern && !hasChinese(pattern)) return pattern;
  return opt.label_en || opt.label_zh;
}

function translateBackendCore(text: string): string {
  for (const [re, fn] of EN_BACKEND_PATTERNS) {
    const m = re.exec(text);
    if (m) return fn(m);
  }
  return text;
}

function localizeQuotedTitles(text: string): string {
  return text.replace(/[「“]([^」”]+)[」”]/g, (whole, inner: string) => {
    const en = titleEnByZh.get(inner);
    return en ? "“" + en + "”" : whole;
  });
}

/** Standard mode hides implementation notes from the visible description. */
export function isAdvancedUi(): boolean {
  if (typeof document === "undefined") return false;
  return document.documentElement.getAttribute("data-ui-mode") === "ADVANCED";
}

export function locVisibleDescription(item: { id: string; description_zh: string; title_zh: string; title_en?: string }, advanced = isAdvancedUi()): string {
  const full = locDescription(item);
  if (advanced) return full;
  const cleaned = humanizeDescription(full);
  if (cleaned) return cleaned;
  if (!full) return full;
  return locTitle({ title_zh: item.title_zh, title_en: item.title_en ?? "" });
}
