import {
  formatCurrentValueFor,
  formatSettingValue,
  isPlaceholderRead,
  type OperationPlan,
  type PlannedChange,
  type SettingDetail,
  type SettingItem,
  type SettingValue,
} from "./types";
import { ACTION_COMMANDS, parseStartupItemsSummary, type StartupRow } from "./actionCommands";
import { isEnglishUi, locControlText, locOptionLabel, locTitleById } from "./locale";
import { formatWifiStatus, isWifiPayload } from "./wifiDisplay";
import { isStructuredPayload, summarizeForDisplay } from "./wireSummary";

const catalog = new Map<string, SettingItem>();
export function rememberOperationSettings(rows: SettingDetail[]): void {
  for (const row of rows) catalog.set(row.item.id, row.item);
}

const COMMAND_SETTINGS = new Set([
  "system.system_restore","devices.device_manager","devices.printers_add_by_ip","apps.installed_apps_uri","update.windows_update_uri","apps.optional_features","privacy.windows_security_uri","update.pause_restore","system.recovery_advanced_startup","personalization.fonts_folder","network.advanced_sharing","network.adapter_advanced","privacy.search_windows","network.wifi_uri","network.vpn_uri","devices.bluetooth_uri","devices.printers_uri","apps.default_apps_uri","system.sound_endpoints","system.sound_volume_mixer","system.display_topology","advanced.flush_dns_cache","advanced.restart_explorer","advanced.cleanmgr","update.optional_updates","system.recovery_reset","personalization.taskbar_corner_overflow","apps.video_playback","accounts.other_users","network.metered_connection","system.battery_saver","network.ethernet_uri","network.dns_profile","network.dns_custom","network.dialup_uri","devices.connected_devices","time.language_features","accessibility.voice_uri","accessibility.eye_control","system.computer_name","apps.app_execution_aliases","apps.windows_features","accessibility.keyboard_page","system.user_profiles","personalization.fonts_installed","system.focus_session_duration","gaming.xbox_networking","system.troubleshoot","apps.startup_impact_view",
  ...Object.keys(ACTION_COMMANDS),
  "system.disk_management",
  "system.storage_spaces",
]);

/** Only command controls can interpret words such as "scan" as read operations. */
export function isReadOnlyOperation(
  settingId: string,
  value: SettingValue,
  item: SettingItem | undefined = catalog.get(settingId)
): boolean {
  if (value.type !== "string") return false;
  if (!COMMAND_SETTINGS.has(settingId) && item?.control.kind !== "action") return false;
  const cmd = value.value.trim().toLowerCase();
  if (["scan", "refresh", "list", "probe", "discover", "diagnose"].includes(cmd)) return true;
  if (settingId === "system.troubleshoot" && cmd.startsWith("diagnose:")) return true;
  if (cmd === "check" && ["update.windows_update_uri", "gaming.xbox_networking"].includes(settingId)) return true;
  if (
    (settingId === "system.disk_management" || settingId === "system.storage_spaces") &&
    ["preview", "preview_shrink", "preview_format"].includes(cmd)
  ) return true;
  return false;
}

export function isReadOnlyPlan(plan: OperationPlan): boolean {
  return plan.changes.length > 0 && plan.changes.every((c) => isReadOnlyOperation(c.setting_id, c.target_value));
}

export function findStartupChange(change: Pick<PlannedChange, "setting_id" | "previous_value" | "target_value">):
  { row: StartupRow | undefined; id: string; enable: boolean } | null {
  if (change.setting_id !== "apps.startup_impact_view" || change.target_value.type !== "string") return null;
  const m = /^(enable|disable):([\s\S]+)$/i.exec(change.target_value.value.trim());
  if (!m) return null;
  const id = m[2].trim();
  const rows = change.previous_value.type === "string" ? parseStartupItemsSummary(change.previous_value.value) : [];
  return {
    row: rows.find((r) => r.id.toLowerCase() === id.toLowerCase()),
    id,
    enable: m[1].toLowerCase() === "enable",
  };
}

export function startupNeedsConfirmation(row: Pick<StartupRow, "id" | "publisher" | "scope" | "impact">): boolean {
  const machine = /hklm\\|本机|所有用户|scheduled_task::|startup_task::hklm/i.test(
    row.id + (row.publisher || "") + (row.scope || "")
  );
  return machine && /高|high/i.test(row.impact || "");
}

const risky = (risk: string | undefined) => {
  const r = String(risk ?? "").toUpperCase();
  return r === "HIGH" || r === "CRITICAL";
};

export function planNeedsConfirmation(plan: OperationPlan): boolean {
  if (isReadOnlyPlan(plan) && !plan.requires_double_confirm) return false;
  if (risky(plan.highest_risk) || plan.requires_double_confirm) return true;
  return plan.changes.some((c) => {
    if (isReadOnlyOperation(c.setting_id, c.target_value)) return false;
    if (risky(c.risk_level)) return true;
    const startup = findStartupChange(c);
    if (startup) {
      if (startup.row) return startupNeedsConfirmation(startup.row);
      // If the row cannot be identified, retain confirmation for machine-wide entries.
      return /hklm\\|所有用户|scheduled_task::|startup_task::hklm/i.test(startup.id);
    }
    return false;
  });
}

function shorten(s: string, max = 90): string {
  const clean = s.replace(/\s+/g, " ").trim();
  return clean.length > max ? clean.slice(0, max - 1) + "…" : clean;
}

const t = (zh: string, en: string) => (isEnglishUi() ? en : zh);

function basename(s: string): string {
  return s.split(/[\\/]/).filter(Boolean).pop() || s;
}

/** Human label for an action target. Returns null for ordinary setting values. */
export function formatActionTarget(settingId: string, value: SettingValue): string | null {
  if (value.type !== "string") return null;
  const raw = value.value.trim();
  const cmd = raw.toLowerCase();
  const item = catalog.get(settingId);
  if (!COMMAND_SETTINGS.has(settingId) && item?.control.kind !== "action") return null;

  if (settingId === "network.wifi_uri") {
    if (cmd === "scan") return t("扫描附近网络", "Scan for nearby networks");
    if (cmd === "disconnect") return t("断开无线网络", "Disconnect Wi-Fi");
    if (raw.startsWith("connect:")) return t("连接：", "Connect to: ") + raw.slice(8);
    if (raw.startsWith("join:")) return t("加入：", "Join: ") + raw.slice(5).split(/[\u001f\t\n]/)[0];
    if (raw.startsWith("import_profile:")) return t("导入无线网络配置", "Import Wi-Fi profile");
  }
  if (cmd === "scan") return t("开始扫描", "Start scan");
  if (cmd === "refresh") return t("刷新状态", "Refresh status");
  if (cmd === "list") return t("读取列表", "Read list");
  if (cmd === "probe") return t("检测状态", "Check status");
  if (cmd === "check") return t("检查", "Check");
  if (cmd === "discover") return t("扫描附近设备", "Scan for nearby devices");
  if (cmd.startsWith("diagnose")) return t("运行诊断", "Run diagnostics");
  if (cmd === "disconnect") return t("断开连接", "Disconnect");

  const labels: Record<string, [string, string]> = {
    open: ["打开", "Open"],
    create: ["创建还原点", "Create restore point"],
    confirm_reboot_winre: ["重新启动到高级启动", "Restart to advanced startup"],
    install_all: ["安装全部更新", "Install all updates"],
    rebuild: ["重建索引", "Rebuild index"],
    remove: ["移除", "Remove"],
  };
  if (labels[cmd]) return t(...labels[cmd]);

  const colon = raw.indexOf(":");
  if (colon > 0) {
    const prefix = raw.slice(0, colon).toLowerCase();
    const rest = raw.slice(colon + 1).split("\u001f")[0];
    const verbs: Record<string, [string, string]> = {
      disable: ["禁用", "Disable"],
      enable: ["启用", "Enable"],
      remove: ["移除", "Remove"],
      uninstall: ["卸载", "Uninstall"],
      confirm_uninstall: ["卸载", "Uninstall"],
      install: ["安装", "Install"],
      connect: ["连接", "Connect"],
      delete: ["删除", "Delete"],
      bind: ["绑定", "Bind"],
      unbind: ["取消绑定", "Unbind"],
    };
    if (verbs[prefix]) {
      let name = rest;
      // Device instance identifiers and registry paths are not useful labels.
      if (/^(PCI|USB|HID|SWD|ACPI|ROOT|HDAUDIO|BTH|SWC)\\/i.test(name) || /^HK(CU|LM)\\/i.test(name)) {
        name = "";
      } else if (/^[a-z]:\\/i.test(name)) {
        name = basename(name);
      }
      const verb = t(...verbs[prefix]);
      if (!name) return verb;
      return t(verb + "：" + name, verb + ": " + name);
    }
  }
  return null;
}

function looksInternal(s: string): boolean {
  return isStructuredPayload(s) ||
    isWifiPayload(s) ||
    s.includes("||") ||
    /(?:^|\s)[a-zA-Z][a-zA-Z0-9_]*=/.test(s) ||
    /^[a-z][a-z0-9]*_[a-z0-9_]+$/i.test(s) ||
    /^[a-z][a-z0-9_]*:/i.test(s) ||
    /[\u0000-\u001f]/.test(s);
}

function displayBefore(change: PlannedChange, item?: SettingItem): string {
  const v = change.previous_value;
  if (v.type === "string") {
    const wifi = formatWifiStatus(v.value);
    if (wifi) return wifi;
    const raw = v.value.trim();
    if (isPlaceholderRead(raw) || raw.toLowerCase() === "check") return t("尚未读取", "Not read yet");
    if (item?.control.kind === "select") {
      const opt = item.control.options.find((o) => o.value === raw);
      if (opt) return locOptionLabel(opt);
    }
    const summary = summarizeForDisplay(raw);
    if (summary) return summary;
    if (looksInternal(raw)) return "";
  }
  if (v.type === "json") return "";
  return formatCurrentValueFor(item, v);
}

function displayTarget(change: PlannedChange, item?: SettingItem): string {
  const v = change.target_value;
  if (v.type === "string") {
    const raw = v.value.trim();
    const wifi = formatWifiStatus(raw);
    if (wifi) return wifi;
    if (item?.control.kind === "select") {
      const opt = item.control.options.find((o) => o.value === raw);
      if (opt) return locOptionLabel(opt);
    }
    const action = formatActionTarget(change.setting_id, v);
    if (action) return action;
    const summary = summarizeForDisplay(raw);
    if (summary) return summary;
    if (looksInternal(raw)) {
      if (item?.control.kind === "action") return locControlText(item.control.action_label);
      return item && !COMMAND_SETTINGS.has(change.setting_id)
        ? t("新的设置值", "New setting value")
        : t("执行所选操作", "Perform the selected action");
    }
  }
  if (v.type === "json") return t("新的设置值", "New setting value");
  return item ? formatCurrentValueFor(item, v) : formatSettingValue(v);
}

export function describeChange(change: PlannedChange): string {
  const item = catalog.get(change.setting_id);
  const title = locTitleById(change.setting_id, change.title_zh);
  const startup = findStartupChange(change);
  if (startup) {
    const name = shorten(startup.row?.name || t("此启动项", "this startup item"), 60);
    return isEnglishUi()
      ? (startup.enable ? "Enable" : "Disable") + " startup for " + name + "."
      : (startup.enable ? "启用" : "禁用") + "「" + name + "」的开机启动。";
  }
  const deleted = (change as PlannedChange & { delete_on_apply?: boolean }).delete_on_apply;
  if (deleted) {
    return t("将「" + title + "」恢复为默认状态。", "Restore “" + title + "” to its default state.");
  }
  const before = shorten(displayBefore(change, item));
  const target = shorten(displayTarget(change, item));
  if (isReadOnlyOperation(change.setting_id, change.target_value)) {
    return t("读取「" + title + "」。", "Read “" + title + "”.");
  }
  const isCommand = COMMAND_SETTINGS.has(change.setting_id) || item?.control.kind === "action";
  if (isCommand && !(item?.control.kind === "select")) {
    // Prefer a concise action description when the previous value is only an inventory.
    if (change.target_value.type === "string") {
      const action = formatActionTarget(change.setting_id, change.target_value);
      if (action) return t("「" + title + "」：" + shorten(action) + "。", title + ": " + shorten(action) + ".");
    }
  }
  if (!before) return t("将「" + title + "」更改为「" + target + "」。", "Change “" + title + "” to “" + target + "”.");
  return t(
    "将「" + title + "」从「" + before + "」更改为「" + target + "」。",
    "Change “" + title + "” from “" + before + "” to “" + target + "”."
  );
}

/** Raw values for collapsed technical details only. Never expose submitted Wi-Fi passwords. */
export function rawValueForDetails(change: PlannedChange, which: "previous" | "target"): string {
  const v = which === "previous" ? change.previous_value : change.target_value;
  if (v.type === "string") {
    if (
      which === "target" &&
      (/^(join|connect_auth|import_profile):/i.test(v.value) || v.value.includes("\u001f"))
    ) return formatActionTarget(change.setting_id, v) || t("已隐藏输入内容", "Input hidden");
    return v.value;
  }
  if (v.type === "none") return "";
  return typeof v.value === "string" ? v.value : JSON.stringify(v.value);
}
