/**
 * Command each generic action button sends. These are the exact strings the
 * backend apply path accepts for that setting. Unknown action settings return
 * null so the button is disabled instead of sending a placeholder value.
 */
export const ACTION_COMMANDS: Record<string, string> = {
  "system.system_restore": "create",
  "advanced.flush_dns_cache": "flush",
  "advanced.restart_explorer": "restart",
  "advanced.cleanmgr": "open",
  "apps.installed_apps_uri": "refresh",
  "apps.optional_features": "refresh",
  "privacy.windows_security_uri": "refresh",
  "update.windows_update_uri": "refresh",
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
