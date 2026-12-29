import { tx } from "./locale";
/**
 * Command each generic action button sends. These are the exact strings the
 * backend apply path accepts for that setting. Unknown action settings return
 * null so the button is disabled instead of sending a placeholder value.
 */
export const ACTION_COMMANDS: Record<string, string> = {
  "system.system_restore": "create",
  "advanced.flush_dns_cache": "flush",
  "advanced.restart_explorer": "restart",
  "advanced.cleanmgr": "scan",
  "apps.installed_apps_uri": "refresh",
  "apps.optional_features": "refresh",
  "apps.windows_features": "refresh",
  // Button labels are 启动…; the backend accepts start and launches the tool when present.
  "accessibility.voice_uri": "start",
  "accessibility.eye_control": "start",
  "privacy.windows_security_uri": "refresh",
  "update.windows_update_uri": "check",
  "update.pause_restore": "resume",
  "update.optional_updates": "scan",
  "system.recovery_reset": "open",
  "system.recovery_advanced_startup": "confirm_reboot_winre",
  "personalization.fonts_folder": "open",
  "network.advanced_sharing": "refresh",
  "network.adapter_advanced": "refresh",
  "privacy.search_windows": "refresh",
  // Endpoint panels render their own buttons; kept here for completeness.
  "devices.bluetooth_uri": "refresh",
  "devices.printers_uri": "refresh",
  "network.wifi_uri": "scan",
  "network.vpn_uri": "refresh",
  "apps.default_apps_uri": "refresh",
  "system.sound_endpoints": "refresh",
  "system.sound_volume_mixer": "refresh",
  "system.display_topology": "refresh",
  "personalization.taskbar_corner_overflow": "refresh",
  "apps.video_playback": "refresh",
  "accounts.other_users": "refresh",
  "network.metered_connection": "refresh",
  "system.battery_saver": "refresh",
  "apps.app_execution_aliases": "refresh",
  "system.computer_name": "refresh",
  "system.focus_session_duration": "refresh",
  "gaming.xbox_networking": "check",
  "system.troubleshoot": "diagnose:network",
  "apps.startup_impact_view": "refresh",
};

export function actionCommandFor(settingId: string): string | null {
  return Object.prototype.hasOwnProperty.call(ACTION_COMMANDS, settingId)
    ? ACTION_COMMANDS[settingId]
    : null;
}

export interface DeviceRow {
  enabled: boolean;
  name: string;
  instanceId: string;
}

/** Parse "devices (N): on|name|instanceId || off|name|instanceId". */
export function parseDeviceSummary(raw: string): DeviceRow[] {
  const m = raw.match(/^devices \(\d+\):\s*([\s\S]*)$/);
  if (!m) return [];
  return m[1]
    .split("||")
    .map((s) => s.trim())
    .filter(Boolean)
    .map((row) => {
      const parts = row.split("|");
      if (parts.length < 3) return null;
      const tag = parts[0].trim();
      const instanceId = parts[parts.length - 1].trim();
      const name = parts.slice(1, -1).join("|").trim();
      if ((tag !== "on" && tag !== "off") || !instanceId) return null;
      return { enabled: tag === "on", name: name || instanceId, instanceId };
    })
    .filter((r): r is DeviceRow => r !== null);
}

export interface TrayIconRow {
  promoted: boolean;
  name: string;
  key: string;
}

/** Parse tray_icons summary with pin|name|key rows. */
export function parseTraySummary(raw: string): TrayIconRow[] {
  const idx = raw.indexOf("|");
  if (idx < 0) return [];
  return raw
    .slice(idx + 1)
    .split("||")
    .map((s) => s.trim())
    .filter(Boolean)
    .map((row) => {
      const parts = row.split("|");
      if (parts.length < 3) return null;
      const tag = parts[0].trim();
      const key = parts[parts.length - 1].trim();
      const name = parts.slice(1, -1).join("|").trim() || key;
      if ((tag !== "pin" && tag !== "overflow") || !key) return null;
      return { promoted: tag === "pin", name, key };
    })
    .filter((r): r is TrayIconRow => r !== null);
}

export interface OtherUserRow {
  enabled: boolean;
  name: string;
}

/** Parse other_users (N): on|Name || off|Name */
export function parseOtherUsersSummary(raw: string): OtherUserRow[] {
  const m = raw.match(/other_users\s*\(\d+\):\s*([\s\S]*)/i);
  if (!m) return [];
  return m[1]
    .split("||")
    .map((s) => s.trim())
    .filter(Boolean)
    .map((row) => {
      const parts = row.split("|");
      if (parts.length < 2) return null;
      const tag = parts[0].trim();
      const name = parts.slice(1).join("|").replace(/\s*\(sandbox\)\s*/i, "").trim();
      if ((tag !== "on" && tag !== "off") || !name) return null;
      return { enabled: tag === "on", name };
    })
    .filter((r): r is OtherUserRow => r !== null);
}

export function parseVideoPlayback(raw: string): { enhance: boolean; hdr: boolean; lowres: boolean } {
  const enhance = /enhance\s*=\s*1/.test(raw);
  const hdr = /hdr\s*=\s*1/.test(raw);
  const lowres = /lowres\s*=\s*1/.test(raw);
  return { enhance, hdr, lowres };
}

export function parseMetered(raw: string): { ethernet: boolean; wifi: boolean } {
  const eth = /ethernet\s*=\s*2/.test(raw);
  const wifi = /wifi\s*=\s*2/.test(raw);
  return { ethernet: eth, wifi };
}

export interface MixerSessionRow {
  pid: number;
  name: string;
  vol: number;
  mute: boolean;
}

/** Parse mixer sessions summary. */
export function parseMixerSummary(raw: string): MixerSessionRow[] {
  const s = raw.trim();
  if (!s.startsWith("mixer ")) return [];
  const idx = s.indexOf(" ; ");
  if (idx < 0) return [];
  const body = s.slice(idx + 3).trim();
  if (!body || body === "session=(none)") return [];
  return body
    .split("||")
    .map((row) => row.trim())
    .filter((row) => row.startsWith("session "))
    .map((row) => {
      let pid = NaN;
      let name = "";
      let vol = 100;
      let mute = false;
      for (const part of row.split(/\s+/)) {
        if (part.startsWith("pid=")) pid = Number(part.slice(4));
        else if (part.startsWith("name=")) name = part.slice(5);
        else if (part.startsWith("vol=")) vol = Number(part.slice(4));
        else if (part.startsWith("mute=")) mute = part.slice(5) === "1";
      }
      if (!Number.isFinite(pid)) return null;
      return {
        pid,
        name: name || "pid:" + pid,
        vol: Math.min(100, Math.max(0, vol || 0)),
        mute,
      };
    })
    .filter((r): r is MixerSessionRow => r !== null);
}

export interface DisplayTopoRow {
  label: string;
  device: string;
  mode: string;
  x: number;
  y: number;
  orientation: number;
  primary: boolean;
}

/** Parse connected-displays summary with optional primary *, pos=x,y, ori=deg. */
export function parseDisplayTopology(raw: string): DisplayTopoRow[] {
  const m = raw.match(/^displays\s*\((\d+)\):\s*([\s\S]*?)(?:\s*;\s*hdr=|$)/i);
  if (!m) return [];
  return m[2]
    .split("||")
    .map((s) => s.trim())
    .filter(Boolean)
    .map((row) => {
      const primary = row.endsWith("*");
      const base = primary ? row.slice(0, -1).trim() : row;
      const open = base.lastIndexOf("(");
      const closeParen = base.lastIndexOf(")");
      if (open < 0 || closeParen < open) {
        return { label: base, device: base, mode: "", x: 0, y: 0, orientation: 0, primary };
      }
      const label = base.slice(0, open).trim();
      const device = base.slice(open + 1, closeParen).trim();
      const rest = base.slice(closeParen + 1).trim();
      let mode = "";
      let x = 0;
      let y = 0;
      let orientation = 0;
      for (const part of rest.split(/\s+/)) {
        if (/^\d+x\d+@\d+$/.test(part)) mode = part;
        else if (part.startsWith("pos=")) {
          const [xs, ys] = part.slice(4).split(",");
          x = Number(xs) || 0;
          y = Number(ys) || 0;
        } else if (part.startsWith("ori=")) {
          const deg = Number(part.slice(4));
          orientation = [0, 90, 180, 270].includes(deg) ? deg : 0;
        }
      }
      return { label: label || device, device, mode, x, y, orientation, primary };
    });
}


export type WindowsUpdateState = "idle" | "up_to_date" | "updates_available" | "error" | "unknown";

export interface WindowsUpdateRow {
  title: string;
  updateId: string;
  sizeKb: number;
}

export interface WindowsUpdateSummary {
  state: WindowsUpdateState;
  count: number;
  lastCheck: string;
  items: WindowsUpdateRow[];
  note: string;
  raw: string;
}

/** Parse windows_update: state=... count=... last_check=... items=title|id|size || ... ; note=... */
export function parseWindowsUpdateSummary(raw: string): WindowsUpdateSummary {
  const s = (raw || "").trim();
  const take = (key: string): string => {
    const re = new RegExp("(?:^|[\\s;])" + key + "=([^;]+)");
    const m = s.match(re);
    return (m?.[1] ?? "").trim();
  };
  const takeScalar = (key: string): string => {
    let v = take(key);
    if (key !== "note" && /\s[a-z_]+=/.test(v)) {
      v = v.split(/\s+[a-z_]+=/)[0].trim();
    }
    return v;
  };
  const stateRaw = takeScalar("state") || (s === "idle" ? "idle" : "unknown");
  const state = (
    ["idle", "up_to_date", "updates_available", "error"].includes(stateRaw)
      ? stateRaw
      : "unknown"
  ) as WindowsUpdateState;
  const count = Number(takeScalar("count") || "0") || 0;
  const lastCheck = takeScalar("last_check") || "never";
  const note = take("note") || "";
  const itemsRaw = take("items");
  const items: WindowsUpdateRow[] = [];
  if (itemsRaw && itemsRaw !== "(none)") {
    for (const row of itemsRaw.split("||").map((x) => x.trim()).filter(Boolean)) {
      const parts = row.split("|");
      if (parts.length < 2) continue;
      const title = parts[0]?.trim() || "";
      const updateId = parts[1]?.trim() || "";
      const sizeKb = Number(parts[2]?.trim() || "0") || 0;
      if (!title || !updateId) continue;
      items.push({ title, updateId, sizeKb });
    }
  }
  return { state, count: items.length ? items.length : count, lastCheck, items, note, raw: s };
}

export interface UpdateHistoryRow {
  date: string;
  result: string;
  title: string;
}

export interface UpdateHistorySummary {
  total: number;
  items: UpdateHistoryRow[];
  note: string;
  raw: string;
}

/** Parse update_history: total=N recent=date|result|title || ... ; note=... */
export function parseUpdateHistorySummary(raw: string): UpdateHistorySummary {
  const s = (raw || "").trim();
  const take = (key: string): string => {
    const re = new RegExp("(?:^|[\\s;])" + key + "=([^;]+)");
    const m = s.match(re);
    return (m?.[1] ?? "").trim();
  };
  const takeScalar = (key: string): string => {
    let v = take(key);
    if (key !== "note" && key !== "recent" && /\s[a-z_]+=/.test(v)) {
      v = v.split(/\s+[a-z_]+=/)[0].trim();
    }
    return v;
  };
  const total = Number(takeScalar("total") || "0") || 0;
  const note = take("note") || "";
  const recent = take("recent");
  const items: UpdateHistoryRow[] = [];
  if (recent && recent !== "(none)") {
    for (const row of recent.split("||").map((x) => x.trim()).filter(Boolean)) {
      const parts = row.split("|");
      if (parts.length < 3) continue;
      const date = parts[0]?.trim() || "";
      const result = parts[1]?.trim() || "";
      const title = parts.slice(2).join("|").trim();
      if (!title) continue;
      items.push({ date, result, title });
    }
  }
  return { total, items, note, raw: s };
}

export function windowsUpdateStateLabel(state: WindowsUpdateState, count: number): string {
  switch (state) {
    case "up_to_date":
      return tx("已是最新");
    case "updates_available":
      return tx("有 ") + count + tx(" 个更新");
    case "idle":
      return tx("未检查");
    case "error":
      return tx("错误");
    default:
      return tx("未知");
  }
}

export function updateHistoryResultLabel(code: string): string {
  switch (String(code).trim()) {
    case "2":
      return tx("成功");
    case "3":
      return tx("成功（需重启）");
    case "4":
      return tx("失败");
    case "5":
      return tx("已中止");
    case "1":
      return tx("进行中");
    case "0":
      return tx("未开始");
    default:
      return code || "?";
  }
}

export interface FocusSessionInfo {
  duration: number;
  active: boolean;
  endAt: number;
  prevDnd: string;
}

export function parseFocusSessionSummary(raw: string): FocusSessionInfo {
  const num = (k: string, def: number) => {
    const m = raw.match(new RegExp(k + "=([0-9]+)"));
    return m ? Number(m[1]) : def;
  };
  const prev = raw.match(/prev_dnd=([^;\s]+)/)?.[1] ?? "off";
  return {
    duration: num("duration", 25),
    active: num("active", 0) === 1,
    endAt: num("end_at", 0),
    prevDnd: prev,
  };
}

export interface XboxNetworkingInfo {
  internet: string;
  xboxLive: string;
  teredo: string;
  nat: string;
  services: Array<{ name: string; status: string }>;
  note: string;
}

export function parseXboxNetworkingSummary(raw: string): XboxNetworkingInfo {
  const pick = (k: string) => raw.match(new RegExp(k + "=([^;]+)"))?.[1]?.trim() ?? "unknown";
  const svcsRaw = pick("services");
  const services =
    svcsRaw && svcsRaw !== "unknown"
      ? svcsRaw
          .split("|")
          .map((p) => {
            const [name, status] = p.split(":");
            return { name: (name ?? "").trim(), status: (status ?? "unknown").trim() };
          })
          .filter((s) => s.name)
      : [];
  return {
    internet: pick("internet"),
    xboxLive: pick("xbox_live"),
    teredo: pick("teredo"),
    nat: pick("nat"),
    services,
    note: pick("note"),
  };
}

export interface FontEntryRow {
  name: string;
  scope: "system" | "user";
  file: string;
}

export function parseFontsDetailedSummary(raw: string): FontEntryRow[] {
  const itemsMatch = raw.match(/;\s*items=([^;]*)/);
  if (itemsMatch && itemsMatch[1].trim() && itemsMatch[1].trim() !== "(none)") {
    return itemsMatch[1]
      .trim()
      .split("||")
      .map((row) => {
        const parts = row.split("|");
        const name = (parts[0] ?? "").trim();
        const scope: "user" | "system" = parts[1]?.trim() === "user" ? "user" : "system";
        const file = (parts[2] ?? "").trim();
        return { name, scope, file };
      })
      .filter((r) => r.name);
  }
  const namesMatch = raw.match(/;\s*names=([^;]*)/);
  if (namesMatch && namesMatch[1].trim()) {
    return namesMatch[1]
      .trim()
      .split("||")
      .map((n) => ({ name: n.trim(), scope: "system" as const, file: "" }))
      .filter((r) => r.name);
  }
  return [];
}

export interface DiskCleanupRow {
  id: string;
  label: string;
  bytes: number;
  requiresAdmin: boolean;
}

export interface DiskCleanupSummary {
  totalBytes: number;
  freedBytes: number;
  categories: DiskCleanupRow[];
  note: string;
}

export function parseDiskCleanupV2Summary(raw: string): DiskCleanupSummary {
  const totalBytes = Number(raw.match(/total_bytes=([0-9]+)/)?.[1] ?? 0);
  const freedBytes = Number(raw.match(/freed_bytes=([0-9]+)/)?.[1] ?? 0);
  const note = raw.match(/note=([^;]+)/)?.[1]?.trim() ?? "";
  const itemsMatch = raw.match(/items=([^;]*)/);
  const itemsRaw = itemsMatch?.[1]?.trim() ?? "";
  const categories: DiskCleanupRow[] =
    itemsRaw && itemsRaw !== "(none)"
      ? itemsRaw
          .split("||")
          .map((row) => {
            const p = row.split("|");
            return {
              id: (p[0] ?? "").trim(),
              label: (p[1] ?? p[0] ?? "").trim(),
              bytes: Number(p[2] ?? 0) || 0,
              requiresAdmin: p[3]?.trim() === "1",
            };
          })
          .filter((c) => c.id)
      : [];
  return { totalBytes, freedBytes, categories, note };
}

export interface TroubleshootCheckRow {
  status: "pass" | "warn" | "fail";
  name: string;
  detail: string;
}

export interface TroubleshootSummary {
  pack: string;
  mode: string;
  checks: TroubleshootCheckRow[];
  note: string;
}

export function parseTroubleshootSummary(raw: string): TroubleshootSummary {
  const pack = raw.match(/pack=([^;\s]+)/)?.[1]?.trim() ?? "network";
  const mode = raw.match(/mode=([^;\s]+)/)?.[1]?.trim() ?? "idle";
  const note = raw.match(/note=([^;]+)/)?.[1]?.trim() ?? "";
  const checksRaw = raw.match(/checks=([^;]*)/)?.[1]?.trim() ?? "";
  const checks: TroubleshootCheckRow[] =
    checksRaw && checksRaw !== "(none)"
      ? checksRaw
          .split("||")
          .map((row) => {
            const p = row.split("|");
            const st = p[0]?.trim();
            const status: "pass" | "warn" | "fail" =
              st === "pass" ? "pass" : st === "fail" ? "fail" : "warn";
            return {
              status,
              name: (p[1] ?? "").trim(),
              detail: (p[2] ?? "").trim(),
            };
          })
          .filter((c) => c.name)
      : [];
  return { pack, mode, checks, note };
}

export interface StartupRow {
  id: string;
  enabled: boolean;
  name: string;
  publisher: string;
  command: string;
  impact: string;
  scope: string; // alias of publisher for older UI
  canToggle: boolean;
}

export function parseStartupItemsSummary(raw: string): StartupRow[] {
  const itemsRaw = raw.match(/items=([^;]*)/)?.[1]?.trim() ?? "";
  if (!itemsRaw || itemsRaw === "(none)") return [];
  return itemsRaw
    .split("||")
    .map((row) => {
      const p = row.split("|");
      // New: id|en|name|publisher|command|impact|can_toggle
      // Mid: id|en|name|publisher|command|impact
      // Old: id|en|name|scope|command
      const publisher = (p[3] ?? "").trim();
      const hasToggle = p.length >= 7;
      const hasImpact = p.length >= 6;
      const command = (hasImpact ? p[4] : p[4] ?? "").trim();
      const impact = (hasImpact ? p[5] : "未评估").trim() || "未评估";
      const canToggle = hasToggle ? p[6]?.trim() !== "0" : !/计划任务/.test(publisher);
      return {
        id: (p[0] ?? "").trim(),
        enabled: p[1]?.trim() === "1",
        name: (p[2] ?? "").trim(),
        publisher,
        command: hasImpact ? command : (p[4] ?? "").trim(),
        impact: hasImpact ? impact : "未评估",
        scope: publisher,
        canToggle,
      };
    })
    .filter((r) => r.id && r.name);
}

export interface InstalledAppRow {
  name: string;
  version: string;
  publisher: string;
  canUninstall: boolean;
}

export function parseInstalledAppsV2Summary(raw: string): InstalledAppRow[] {
  const itemsRaw = raw.match(/items=([^;]*)/)?.[1]?.trim() ?? "";
  if (!itemsRaw || itemsRaw === "(none)") return [];
  return itemsRaw
    .split("||")
    .map((row) => {
      const p = row.split("|");
      return {
        name: (p[0] ?? "").trim(),
        version: (p[1] ?? "").trim(),
        publisher: (p[2] ?? "").trim(),
        canUninstall: p[3]?.trim() === "1",
      };
    })
    .filter((r) => r.name);
}

export function formatBytesHuman(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let idx = 0;
  let val = bytes;
  while (val >= 1024 && idx < units.length - 1) {
    val /= 1024;
    idx += 1;
  }
  return idx === 0 ? `${Math.round(val)} B` : `${val.toFixed(1)} ${units[idx]}`;
}
