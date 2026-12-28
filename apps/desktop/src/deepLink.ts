export type DeepLinkTarget =
  | { kind: "view"; view: string }
  | { kind: "search"; query: string }
  | { kind: "item"; settingId: string };

const KNOWN_VIEWS = new Set([
  "home",
  "search",
  "snapshots",
  "history",
  "audit",
  "app-settings",
  "advanced",
]);

/**
 * Parse a rudderset:// deep-link URL passed on startup argv.
 * Supported forms:
 * - rudderset://settings/<category>
 * - rudderset://search?q=<query>
 * - rudderset://item/<setting_id>
 * - rudderset://snapshots | history | audit | app-settings | home
 */
export function parseDeepLink(raw: string | null | undefined): DeepLinkTarget | null {
  if (!raw) return null;
  const trimmed = raw.trim();
  if (!/^rudderset:\/\//i.test(trimmed)) return null;

  const rest = trimmed.slice("rudderset://".length);
  const [pathPart, queryPart = ""] = rest.split("?");
  const segments = pathPart
    .split("/")
    .map((s) => s.trim())
    .filter(Boolean);
  if (segments.length === 0) return { kind: "view", view: "home" };

  const head = segments[0].toLowerCase();
  if (head === "settings" && segments[1]) {
    return { kind: "view", view: `cat:${decodeURIComponent(segments[1])}` };
  }
  if (head === "item" && segments[1]) {
    return { kind: "item", settingId: decodeURIComponent(segments.slice(1).join("/")) };
  }
  if (head === "search") {
    const params = new URLSearchParams(queryPart);
    const q = params.get("q") ?? (segments[1] ? decodeURIComponent(segments[1]) : "");
    return { kind: "search", query: q };
  }
  if (KNOWN_VIEWS.has(head)) {
    return { kind: "view", view: head };
  }
  return null;
}
