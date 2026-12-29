import { isEnglishUi, tx, txBackend } from "./locale";
import { formatWifiStatus } from "./wifiDisplay";
import {
  formatBytesHuman,
  parseDiskCleanupV2Summary,
  parseFocusSessionSummary,
  parseFontsDetailedSummary,
  parseInstalledAppsV2Summary,
  parseStartupItemsSummary,
  parseTroubleshootSummary,
  parseWindowsUpdateSummary,
  parseXboxNetworkingSummary,
  windowsUpdateStateLabel,
} from "./actionCommands";

/**
 * Structured backend payloads ("startup_items: count=8; items=a|1|...||b|0|...")
 * are meant for the in-app panels, never for direct display. This turns them into
 * a short human-readable summary for "当前：" lines (cards, search, palette,
 * history, snapshots). Returns null when the string is not a structured payload.
 */

function field(raw: string, key: string): string | undefined {
  const m = raw.match(new RegExp("(?:^|[\s;:])" + key + "=([^;\s]*)", "i"));
  return m?.[1]?.trim();
}

function countOf(raw: string, key: string): number | null {
  const m = raw.match(new RegExp("(?:^|[\\s;])" + key + "=([0-9]+)"));
  if (!m) return null;
  const n = Number(m[1]);
  return Number.isFinite(n) ? n : null;
}

function pipeCount(v: string | undefined): number {
  if (!v || v === "(none)") return 0;
  return v.split("||").map((s) => s.trim()).filter(Boolean).length;
}

const STATUS_WORDS: Record<string, string> = {
  ok: "正常",
  connected: "已连接",
  running: "运行中",
  stopped: "已停止",
  open: "开放",
  moderate: "中等",
  strict: "严格",
  qualified: "合格",
  unknown: "未知",
  unavailable: "不可用",
  failed: "失败",
  error: "错误",
  blocked: "受阻",
  disconnected: "未连接",
};

function statusWord(v: string): string {
  const key = v.trim().toLowerCase();
  const zh = STATUS_WORDS[key];
  return zh ? tx(zh) : v;
}

const TROUBLESHOOT_PACK_NAMES: Record<string, string> = {
  network: "网络诊断与修复",
  audio: "音频诊断与修复",
  windows_update: "Windows 更新诊断",
  bluetooth: "蓝牙诊断与修复",
  print_spooler: "打印后台处理诊断",
};

const WIRE_PREFIX = /^([a-z][a-z0-9_]{1,40}):(?:\s|$)/;

export function isStructuredPayload(raw: string): boolean {
  const s = raw.trim();
  if (!WIRE_PREFIX.test(s)) return false;
  return s.includes("||") || /(?:^|[\s;])[a-z_]+=/.test(s);
}

export function summarizeStructuredCurrent(rawInput: string): string | null {
  const raw = rawInput.trim();
  const wifi = formatWifiStatus(raw);
  if (wifi !== null) return wifi;
  const m = raw.match(WIRE_PREFIX);
  if (!m) return null;
  const prefix = m[1];

  switch (prefix) {
    case "startup_items": {
      const rows = parseStartupItemsSummary(raw);
      const total = rows.length || countOf(raw, "count") || 0;
      const on = rows.filter((r) => r.enabled).length;
      if (rows.length === 0) return total ? total + tx(" 项启动项") : tx("未发现启动项");
      if (isEnglishUi()) return total + " startup items (" + on + " enabled)";
      return total + tx(" 项启动项（已启用 ") + on + tx(" 项）");
    }
    case "installed_apps": {
      const rows = parseInstalledAppsV2Summary(raw);
      const total = rows.length || countOf(raw, "count") || 0;
      return total ? tx("已安装 ") + total + tx(" 个应用") : tx("未读取到已安装应用");
    }
    case "fonts_installed": {
      const rows = parseFontsDetailedSummary(raw);
      const total = countOf(raw, "total") ?? rows.length;
      const machine = countOf(raw, "machine");
      const user = countOf(raw, "user");
      if (!total) return tx("未读取到字体");
      const base = tx("已安装 ") + total + tx(" 个字体");
      return machine !== null && user !== null
        ? base + tx("（系统 ") + machine + tx(" · 用户 ") + user + "）"
        : base;
    }
    case "disk_cleanup": {
      const info = parseDiskCleanupV2Summary(raw);
      const bits: string[] = [];
      if (info.categories.length) bits.push(info.categories.length + tx(" 个清理类别"));
      if (info.totalBytes > 0) bits.push(tx("可释放 ") + formatBytesHuman(info.totalBytes));
      if (info.freedBytes > 0) bits.push(tx("已释放 ") + formatBytesHuman(info.freedBytes));
      return bits.length ? bits.join(" · ") : tx("尚未扫描");
    }
    case "troubleshoot": {
      const info = parseTroubleshootSummary(raw);
      if (!info.checks.length || info.mode === "idle") return tx("尚未运行诊断");
      const pass = info.checks.filter((c) => c.status === "pass").length;
      const warn = info.checks.filter((c) => c.status === "warn").length;
      const fail = info.checks.filter((c) => c.status === "fail").length;
      const packName = TROUBLESHOOT_PACK_NAMES[info.pack];
      const pack = packName ? tx(packName) : info.pack;
      const parts = [tx("通过 ") + pass];
      if (warn) parts.push(tx("警告 ") + warn);
      if (fail) parts.push(tx("异常 ") + fail);
      return pack + " · " + parts.join(" · ");
    }
    case "xbox_networking": {
      const info = parseXboxNetworkingSummary(raw);
      return (
        "Internet " + statusWord(info.internet) +
        " · Xbox Live " + statusWord(info.xboxLive) +
        " · NAT " + statusWord(info.nat)
      );
    }
    case "focus_session": {
      const info = parseFocusSessionSummary(raw);
      return info.active
        ? tx("专注进行中 · ") + info.duration + tx(" 分钟")
        : tx("未开始专注 · 时长 ") + info.duration + tx(" 分钟");
    }
    case "windows_update": {
      const wu = parseWindowsUpdateSummary(raw);
      const base = windowsUpdateStateLabel(wu.state, wu.count);
      if (wu.lastCheck && wu.lastCheck !== "never") {
        return base + tx(" · 检查于 ") + wu.lastCheck;
      }
      return base;
    }
    case "cabc": {
      // Content-adaptive brightness is driver-owned; never surface probe fields.
      return tx("内容自适应亮度由显示驱动决定，应用内仅探测，不能直接开关。");
    }
    case "power_timeout": {
      const kind = (raw.match(/\bkind=([^;\s]+)/i)?.[1] || "").toLowerCase();
      const mins = raw.match(/\b(?:ac_minutes|dc_minutes)=([^;\s]+)/i)?.[1];
      const kindZh =
        kind === "sleep" ? tx("睡眠") :
        kind === "display" || kind === "monitor" ? tx("关闭屏幕") :
        kind === "hibernate" ? tx("休眠") :
        kind === "disk" ? tx("关闭硬盘") :
        kind || tx("电源超时");
      if (!mins || mins === "(unparsed)" || mins === "unparsed") {
        return kindZh + " · " + tx("未解析");
      }
      if (mins === "0" || mins === "never") return kindZh + " · " + tx("从不");
      return kindZh + " · " + mins + " " + tx("分钟");
    }
    case "adaptive_brightness": {
      const enabled = field(raw, "Enabled");
      if (enabled === "1") return tx("环境光自适应：开");
      if (enabled === "0") return tx("环境光自适应：关");
      return tx("环境光自适应：未知");
    }
    default:
      break;
  }

  if (!isStructuredPayload(raw)) return null;

  // Generic fallback for other key=value payloads: never show pipe-delimited dumps.
  const head = raw.split(/\s;\s|;\s*items=|;\s*names=/)[0] ?? raw;
  const pairs = head
    .replace(WIRE_PREFIX, "")
    .split(/;\s*/)
    .map((p) => p.trim())
    .filter((p) => p && !p.includes("||") && !p.startsWith("note="));
  const listCounts: string[] = [];
  const itemsN = pipeCount(field(raw, "items"));
  if (itemsN) listCounts.push(itemsN + tx(" 项"));
  const friendlyPairs = pairs
    .map((pair) => {
      const m = pair.match(/^([a-z_]+)=(.*)$/i);
      if (!m) return pair;
      const key = m[1].toLowerCase();
      const val = m[2];
      if (key === "ambient") {
        if (val === "unknown") return tx("环境光自适应：未知");
        if (val === "1") return tx("环境光自适应：开");
        if (val === "0") return tx("环境光自适应：关");
      }
      if (val === "(unparsed)" || val === "unparsed") return tx("未解析");
      return null;
    })
    .filter((x): x is string => !!x);
  if (friendlyPairs.length) return friendlyPairs.join(" · ");
  if (listCounts.length) return tx("已读取 ") + listCounts.join(" · ");
  return tx("已读取详细状态");
}

/** Summaries may still contain backend Chinese labels; translate those in English mode. */
export function summarizeForDisplay(raw: string): string | null {
  // Preserve case-sensitive network names; the Wi-Fi summary is already localized.
  const wifi = formatWifiStatus(raw);
  if (wifi !== null) return wifi;
  const s = summarizeStructuredCurrent(raw);
  return s === null ? null : txBackend(s);
}
