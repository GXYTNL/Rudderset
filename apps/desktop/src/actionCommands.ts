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
