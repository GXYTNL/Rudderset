import { tx } from "./locale";
/** DNS profile helpers shared by SettingCard and tests. */

export const DNS_PRESET_IDS = ["dhcp", "alidns", "aliyun", "cloudflare", "google"] as const;
export type DnsPresetId = (typeof DNS_PRESET_IDS)[number];

export interface DnsCustomFields {
  v4Primary: string;
  v4Secondary: string;
  v6Primary: string;
  v6Secondary: string;
}

export const EMPTY_DNS_CUSTOM: DnsCustomFields = {
  v4Primary: "",
  v4Secondary: "",
  v6Primary: "",
  v6Secondary: "",
};

const PRESET_IPS: Record<string, { v4: string[]; v6?: string[] }> = {
  alidns: { v4: ["223.5.5.5", "223.6.6.6"] },
  aliyun: { v4: ["223.5.5.5", "223.6.6.6"] },
  cloudflare: {
    v4: ["1.1.1.1", "1.0.0.1"],
    v6: ["2606:4700:4700::1111", "2606:4700:4700::1001"],
  },
  google: {
    v4: ["8.8.8.8", "8.8.4.4"],
    v6: ["2001:4860:4860::8888", "2001:4860:4860::8844"],
  },
};

export function isIpv4(s: string): boolean {
  const parts = s.trim().split(".");
  if (parts.length !== 4) return false;
  return parts.every((p) => {
    if (!/^\d{1,3}$/.test(p)) return false;
    const n = Number(p);
    return n >= 0 && n <= 255;
  });
}

/** Accept compressed/full IPv6; reject empty and obvious garbage. */
export function isIpv6(s: string): boolean {
  const t = s.trim();
  if (!t || t.includes(" ")) return false;
  if (!t.includes(":")) return false;
  if ((t.match(/::/g) || []).length > 1) return false;
  const halves = t.split("::");
  const check = (side: string) => {
    if (side === "") return true;
    const groups = side.split(":");
    return groups.every((g) => /^[0-9a-fA-F]{1,4}$/.test(g));
  };
  if (halves.length === 1) {
    const groups = t.split(":");
    return groups.length === 8 && check(t);
  }
  return halves.length === 2 && check(halves[0]) && check(halves[1]);
}

export function encodeDnsCustom(fields: DnsCustomFields): string {
  const v4 = [fields.v4Primary.trim(), fields.v4Secondary.trim()].filter(Boolean);
  const v6 = [fields.v6Primary.trim(), fields.v6Secondary.trim()].filter(Boolean);
  const parts: string[] = [];
  if (v4.length) parts.push("custom:" + v4.join(","));
  else parts.push("custom:");
  if (v6.length) parts.push("v6:" + v6.join(","));
  return parts.join(";");
}

export function parseDnsCustom(raw: string): DnsCustomFields | null {
  const s = raw.trim();
  if (!s.startsWith("custom:") && !s.startsWith("custom;")) return null;
  let v4Part = "";
  let v6Part = "";
  for (const seg of s.split(";")) {
    const t = seg.trim();
    if (t.startsWith("custom:")) v4Part = t.slice("custom:".length);
    else if (t.startsWith("v6:")) v6Part = t.slice("v6:".length);
  }
  const v4 = v4Part.split(",").map((x) => x.trim()).filter(Boolean);
  const v6 = v6Part.split(",").map((x) => x.trim()).filter(Boolean);
  return {
    v4Primary: v4[0] ?? "",
    v4Secondary: v4[1] ?? "",
    v6Primary: v6[0] ?? "",
    v6Secondary: v6[1] ?? "",
  };
}

export function validateDnsCustomFields(fields: DnsCustomFields): string | null {
  const v4p = fields.v4Primary.trim();
  const v4s = fields.v4Secondary.trim();
  const v6p = fields.v6Primary.trim();
  const v6s = fields.v6Secondary.trim();
  if (!v4p && !v6p) return tx("请至少填写一个 IPv4 或 IPv6 首选 DNS");
  if (v4p && !isIpv4(v4p)) return tx("IPv4 首选地址无效");
  if (v4s && !isIpv4(v4s)) return tx("IPv4 备用地址无效");
  if (v4s && !v4p) return tx("填写 IPv4 备用前请先填写首选");
  if (v6p && !isIpv6(v6p)) return tx("IPv6 首选地址无效");
  if (v6s && !isIpv6(v6s)) return tx("IPv6 备用地址无效");
  if (v6s && !v6p) return tx("填写 IPv6 备用前请先填写首选");
  return null;
}

/**
 * Coerce a select's controlled value to a real option.
 * Returning an unmatched raw summary is what made WebView2 native <select>
 * paint garbled glyph rows on the DNS page.
 */
export function selectControlValue(
  raw: string,
  options: { value: string }[],
  fallback = ""
): string {
  if (!options.length) return fallback;
  if (options.some((o) => o.value === raw)) return raw;
  const mode = (raw.split("|")[0] ?? raw).trim();
  if (options.some((o) => o.value === mode)) return mode;
  if (raw.startsWith("custom:") || raw.startsWith("custom;")) {
    if (options.some((o) => o.value === "custom")) return "custom";
  }
  const inferred = inferDnsPresetFromSummary(raw);
  if (inferred && options.some((o) => o.value === inferred)) return inferred;
  if (inferred === "custom" && options.some((o) => o.value === "custom")) return "custom";
  return options[0]?.value ?? fallback;
}

export function inferDnsPresetFromSummary(raw: string): string | null {
  const s = raw.toLowerCase();
  const ipv4s = Array.from(s.matchAll(/\b(\d{1,3}(?:\.\d{1,3}){3})\b/g)).map((m) => m[1]);
  if (ipv4s.length === 0) {
    if (s.includes("dhcp_or_none") || s.includes(":dhcp") || /\bdhcp\b/.test(s)) return "dhcp";
    return null;
  }
  const set = new Set(ipv4s);
  for (const [id, preset] of Object.entries(PRESET_IPS)) {
    if (preset.v4.every((ip) => set.has(ip))) return id === "aliyun" ? "alidns" : id;
  }
  if (ipv4s.some((ip) => ip !== "0.0.0.0")) return "custom";
  return "dhcp";
}

export function dnsFieldsFromSummary(raw: string): DnsCustomFields {
  const ipv4s = Array.from(raw.matchAll(/\b(\d{1,3}(?:\.\d{1,3}){3})\b/g)).map((m) => m[1]);
  const ipv6s = Array.from(raw.matchAll(/\b([0-9a-fA-F:]*:[0-9a-fA-F:]*)\b/g))
    .map((m) => m[1])
    .filter((t) => t.includes(":") && !t.includes(".") && isIpv6(t));
  const uniq4 = [...new Set(ipv4s)];
  const uniq6 = [...new Set(ipv6s)];
  return {
    v4Primary: uniq4[0] ?? "",
    v4Secondary: uniq4[1] ?? "",
    v6Primary: uniq6[0] ?? "",
    v6Secondary: uniq6[1] ?? "",
  };
}
