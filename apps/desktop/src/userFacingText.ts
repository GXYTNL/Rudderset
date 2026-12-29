/**
 * User-facing text cleanup.
 *
 * Visible standard-mode descriptions and safety notes should be human sentences.
 * Original technical text stays under 详情. Cleanup only removes whole
 * parenthetical notes or whole implementation clauses. It never deletes words
 * from the middle of a human phrase.
 */

const HAN = /[\u3400-\u9fff]/;

const TECH =
  /(powercfg|注册表|registr|\bHK(CU|LM|CR|U)\b|\\|\bSPI_|\bSKF_|\bMKF_|\bHCF_|CloudStore|\bGUID\b|\bREG_[A-Z]+\b|Win32|SystemParametersInfo|\bWMI\b|\bAPI\b|DisplayConfig|PersonalizationCSP|\bwaveOut\b|WheelScrollChars|\btzutil\b|TimeZoneKeyName|\.cpl\b|\.exe\b|\.sys\b|\bScoobe\b|\bCABC\b|\bsysdm\b|\bWUA\b|\bCLSID\b|UserChoice|\bms-settings\b|optionalfeatures|回读|read-?back|\b[a-z][a-z0-9]*\.[a-z][a-z0-9_]*\b|\b[A-Za-z]+_[A-Za-z0-9_]+\b|\bDisabled\b|\bProfileList\b|\bPnP\b|NetworkOperatorTetheringManager|\bWinRT\b)/;

function isTechnical(text: string): boolean {
  return TECH.test(text);
}

/** Parentheticals that are ordinary words, not implementation notes. */
const HUMAN_PARENS = new Set([
  "teams",
  "toast",
  "aero peek",
  "aero shake",
  "metric",
  "u.s.",
  "caret",
  "winre",
  "rsAT",
]);

function parenIsTechnical(inner: string): boolean {
  const t = inner.trim();
  if (!t) return false;
  if (HUMAN_PARENS.has(t.toLowerCase())) return false;
  if (/^(Teams|Toast|Aero Peek|Aero Shake|Metric|U\.S\.|caret|WinRE)$/i.test(t)) return false;
  return isTechnical(t);
}

function humanSegments(inner: string, zh: boolean): string[] {
  const parts = inner.split(zh ? /[；;，,]/ : /[；;]/).map((p) => p.trim()).filter(Boolean);
  const kept: string[] = [];
  for (const part of parts) {
    if (parenIsTechnical(part)) continue;
    // Drop fragments that only make sense next to a removed identifier.
    if (/^(对应|并同步|不是|写入|反转|同步|writes?|reads?)$/i.test(part)) continue;
    if (/^(不是|对应)\s*$/.test(part)) continue;
    kept.push(part);
  }
  return kept;
}

function replaceParen(inner: string, open: string, close: string): string {
  if (!parenIsTechnical(inner)) return open + inner + close;
  const zh = HAN.test(inner);
  const kept = humanSegments(inner, zh || HAN.test(inner));
  if (!kept.length) return "";
  const joiner = zh ? "；" : "; ";
  return open + kept.join(joiner) + close;
}

function tidy(text: string): string {
  return text
    .replace(/[ \t]{2,}/g, " ")
    .replace(/\s+([，。；、）])/g, "$1")
    .replace(/（\s*）/g, "")
    .replace(/\(\s*\)/g, "")
    .replace(/\s+([,.])(?=\s|$)/g, "$1")
    .replace(/[，,；;]\s*$/g, "")
    .trim();
}

function stripReadbackSuffix(part: string): string {
  return part
    .replace(/并回读(确认|状态|验证)?\s*$/g, "")
    .replace(/,?\s*(and )?adjust each app's volume and mute with read-back confirmation/g, (m) => m.replace(/ with read-back confirmation/, ""))
    .replace(/\s+with read-back confirmation\s*$/i, "");
}

function clauseIsDroppableImplementation(clause: string): boolean {
  const c = clause.trim();
  if (!c) return false;
  // Cross references such as "缩放见 system.display_scale" are implementation pointers.
  if (/\b[a-z][a-z0-9]*\.[a-z][a-z0-9_]*\b/.test(c) && /(见|see|参见)/i.test(c)) return true;
  if (/(CloudStore|注册表|registry|回读|read-?back|reads? it back)/i.test(c) && /(写入|读写|读取|回读|writes?|reads?|registry|注册表|CloudStore)/i.test(c)) {
    return true;
  }
  if (/注册表仍可回读/.test(c)) return true;
  return false;
}

function dropImplementationClauses(text: string): string {
  const zh = HAN.test(text);
  const sentences = text.split(/(?<=[。！？])|(?<=\.\s)/);
  const rebuilt = sentences.map((sentence) => {
    const m = sentence.match(/([。！？]\s*|\.\s*)$/);
    const ending = m?.[0] ?? "";
    const body = ending ? sentence.slice(0, sentence.length - ending.length) : sentence;
    const parts = body.split(/([；;，,])/);
    // Only drop a clause when another human clause remains.
    const clauses: Array<{ text: string; sep: string; raw: string }> = [];
    let sep = "";
    for (const part of parts) {
      if (/^[；;，,]$/.test(part)) {
        sep = part;
        continue;
      }
      clauses.push({ text: stripReadbackSuffix(part), sep, raw: part } as { text: string; sep: string; raw: string });
      sep = "";
    }
    const kept = clauses.filter((c, idx) => c.text.trim() && (idx === 0 || !clauseIsDroppableImplementation(c.text)));
    const strippedAny = clauses.some((c) => c.raw !== c.text);
    if (!strippedAny && kept.length === clauses.filter((c) => c.text.trim()).length) return sentence;
    if (!kept.length) return sentence; // never delete the whole sentence
    let joined = kept[0].text.trim();
    for (let i = 1; i < kept.length; i++) {
      const s = kept[i].sep;
      joined += (s === "，" || s === "," ? (zh ? "，" : ", ") : zh ? "；" : "; ") + kept[i].text.trim();
    }
    return joined + ending;
  });
  return rebuilt.join("");
}

/** Conservative visible description. Original text should be kept under 详情. */
export function humanizeDescription(text: string): string {
  if (!text) return text;
  let out = text.replace(/（([^（）]*)）/g, (_m, inner: string) => replaceParen(inner, "（", "）"));
  out = out.replace(/\s?\(([^()]*)\)/g, (_m, inner: string) => {
    const cleaned = replaceParen(inner, "(", ")");
    return cleaned ? " " + cleaned : "";
  });
  out = dropImplementationClauses(out);
  out = stripKnownPaths(out);
  out = out.replace(/\bSmartClipboard\b/g, "");
  out = out.replace(/并同步\s*LockScreenToastEnabled/g, "");
  out = out.replace(/also syncs LockScreenToastEnabled/g, "");
  out = out.replace(/勿与 LiveCaptions 混淆/g, "勿与「实时字幕」混淆");
  out = out.replace(/do not confuse with LiveCaptions/g, "do not confuse with live captions");
  out = out.replace(/同分项 Native 开关/g, "同分项的原生开关");
  out = out.replace(/the separate Native switches/g, "the separate built-in switches");
  out = out.replace(/并回读确认/g, "");
  out = out.replace(/并回读状态/g, "");
  out = out.replace(/[（(]\s*[）)]/g, "");
  out = tidy(out);
  if (!/[\u3400-\u9fffA-Za-z]/.test(out)) return text;
  // If internals remain, do not show a half-cleaned sentence.
  if (isTechnical(out) && !isMostlyHumanLeftover(out)) {
    const fallback = stripKnownPaths(out);
    if (fallback && !isTechnical(fallback) && /[\u3400-\u9fffA-Za-z]/.test(fallback)) return tidy(fallback);
    return "";
  }
  return out;
}

function isMostlyHumanLeftover(text: string): boolean {
  // Product names that match the technical pattern but are fine to show.
  const cleaned = text
    .replace(/\b(OneDrive|PowerShell|Wi-Fi|DirectX|Hyper-V|Game Bar|ClearType|SmartScreen|BitLocker|Phone Link)\b/g, "")
    .replace(/\b(iPhone|macOS)\b/g, "");
  return !isTechnical(cleaned);
}

function stripKnownPaths(text: string): string {
  return text
    .replace(/读写\s*Accessibility\\+CaptionsOn/g, "设置字幕显示").replace(/Read and write\s*Accessibility\\+CaptionsOn/g, "Turn captions on or off")
    .replace(/读写\s*(?=（|\()/g, "设置字幕显示")
    .replace(/Internet Settings\\+AutoConfigURL/g, HAN.test(text) ? "代理自动配置脚本地址" : "the proxy auto-config script address")
    .replace(/Internet Settings\\+ProxyOverride/g, HAN.test(text) ? "代理例外列表" : "the proxy bypass list")
    .replace(/%LOCALAPPDATA%\\+Microsoft\\+WindowsApps/g, HAN.test(text) ? "应用执行别名目录" : "the app execution alias folder");
}

const RISK_ZH: Record<string, string> = { LOW: "低", MEDIUM: "中", HIGH: "高", CRITICAL: "严重" };

export function riskLabel(risk: string, english: boolean): string {
  if (english) return risk;
  return RISK_ZH[risk.toUpperCase()] ?? risk;
}

const PLAIN_NOTE_ZH = "请核对下方的原值与目标值，确认后再执行。";
const PLAIN_NOTE_EN = "Review the current and target values below before confirming.";

const NOTE_TECH =
  /(powercfg|注册表|registr|\bHK(CU|LM|CR|U)\b|\\|\bSPI_|CloudStore|\bGUID\b|\bREG_[A-Z]+\b|Win32|SystemParametersInfo|回读|read-?back|\b[a-z][a-z0-9]*\.[a-z][a-z0-9_]*\b|\b[A-Za-z]+_[A-Za-z0-9_]+\b|\b[A-Z][a-z0-9]+[A-Z][A-Za-z0-9]*\b|\b[a-z]+[A-Z][A-Za-z0-9]*\b|\bNative\b|\bWinRT\b|\bAPI\b|\.exe\b|\.sys\b|\.cpl\b|\btzutil\b|\bWUA\b)/;

function noteSentenceIsTechnical(sentence: string): boolean {
  const t = sentence.replace(/\b(OneDrive|PowerShell|Rudderset|Windows|DirectX|Hyper-V)\b/g, "");
  if (NOTE_TECH.test(t)) return true;
  if (/^(写入|只写入|开关取反)/.test(t.trim())) return true;
  if (/^(Writes?|Reads?)\b/i.test(t.trim())) return true;
  return false;
}

/**
 * Human text for the yellow note.
 * Keeps whole human sentences only. If none remain, shows a plain confirmation sentence.
 * The original note belongs under collapsed details.
 */
export function humanizeSafetyNote(note: string, english: boolean): string {
  const original = (note ?? "").trim();
  if (!original) return "";
  let s = original.replace(/^(Native|NATIVE|Managed|MANAGED|ReadOnly|READ ONLY|URI|APP)\s*(\([^)]*\)|（[^）]*）)?\s*[：:]\s*/i, "");
  s = s.replace(/（([^（）]*)）/g, (_m, inner: string) => replaceParen(inner, "（", "）"));
  s = s.replace(/\s?\(([^()]*)\)/g, (_m, inner: string) => {
    const cleaned = replaceParen(inner, "(", ")");
    return cleaned ? " " + cleaned : "";
  });
  const sentences = s
    .split(/(?<=[。！？])\s*/)
    .flatMap((sentence) => {
      if (HAN.test(sentence)) return [sentence];
      return sentence.split(/(?<=\.)\s+(?=[A-Z])/);
    })
    .map((x) => x.trim())
    .filter(Boolean);
  const kept: string[] = [];
  for (const sentence of sentences) {
    const endingMatch = sentence.match(/[。！？.]$/);
    const ending = endingMatch ? endingMatch[0] : "";
    const body = ending ? sentence.slice(0, -1) : sentence;
    const clauses = body.split(/[；;]/).map((c) => c.trim()).filter(Boolean);
    const human = clauses.filter((c) => !noteSentenceIsTechnical(c) && !/见\s*$/.test(c) && !/\bsee\s*$/i.test(c) && !/^(开|关)\s*(\([^)]*\))?\s*=/.test(c) && !/\b(pid|until)\s*=/.test(c) && !/ms-settings/i.test(c));
    if (!human.length) continue;
    let joined = human.join(HAN.test(sentence) ? "；" : "; ");
    if (noteSentenceIsTechnical(joined)) continue;
    if (ending) joined += ending === "." && HAN.test(original) ? "。" : ending;
    else if (HAN.test(sentence)) joined += "。";
    kept.push(joined);
  }
  let out = kept.join(HAN.test(original) ? "" : " ").trim();
  out = tidy(out);
  if (!out || noteSentenceIsTechnical(out)) return english ? PLAIN_NOTE_EN : PLAIN_NOTE_ZH;
  return out;
}

export function noteNeedsDetails(note: string, shown: string): boolean {
  const original = (note ?? "").trim();
  if (!original) return false;
  return original !== shown;
}
