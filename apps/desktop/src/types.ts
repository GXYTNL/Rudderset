import { summarizeForDisplay } from "./wireSummary";
import { wifiActionLabel } from "./wifiDisplay";
import { tx, txValue, locOptionLabel } from "./locale";
import { labelWireValue } from "./valueLabels";
export type ImplementationStatus =
  | "NATIVE"
  | "APP_PREFERENCE"
  | "MANAGED"
  | "URI"
  | "READ_ONLY"
  | "UNSUPPORTED"
  | "PLANNED";

export type RiskLevel = "LOW" | "MEDIUM" | "HIGH" | "CRITICAL";
export type PermissionScope = "READ_ONLY" | "USER" | "ADMIN" | "SYSTEM";
export type AppMode = "STANDARD" | "ADVANCED";
export type ProviderMode = "windows_native" | "sandbox_simulation";

export type SettingCategory =
  | "system"
  | "bluetooth_and_devices"
  | "network_and_internet"
  | "personalization"
  | "apps"
  | "accounts"
  | "time_and_language"
  | "gaming"
  | "accessibility"
  | "privacy_and_security"
  | "windows_update"
  | "advanced_management"
  | "integration_center";

export type SettingValue =
  | { type: "bool"; value: boolean }
  | { type: "int"; value: number }
  | { type: "string"; value: string }
  | { type: "string_list"; value: string[] }
  | { type: "json"; value: unknown }
  | { type: "none" };

export interface SelectOption {
  value: string;
  label_zh: string;
  label_en: string;
}

export type SettingControl =
  | { kind: "toggle" }
  | { kind: "select"; options: SelectOption[] }
  | { kind: "range"; min: number; max: number; step: number; unit: string }
  | { kind: "text"; placeholder: string }
  | { kind: "action"; action_label: string }
  | { kind: "uri_link" }
  | { kind: "read_only" };

const POWER_MODE_LABELS: Record<string, string> = {
  balanced: "平衡",
  power_saver: "节能",
  high_performance: "高性能",
  ultimate_performance: "卓越性能",
};

const PLACEHOLDER_READS = new Set(["idle", "refresh", "ready", "scan", "list", "probing"]);

/** True when a stored string is only a command placeholder (e.g. "idle"), not a real read-back value. */
export function isPlaceholderRead(raw: string): boolean {
  return PLACEHOLDER_READS.has(raw.trim().toLowerCase());
}

/**
 * Human current value for a specific setting (search results, palette, history).
 * Uses the setting's own option labels, so timeouts show 「从不」/「N 分钟」/「N 小时」
 * and power modes show 「平衡」 instead of raw wire tokens.
 */
export function formatCurrentValueFor(
  item: Pick<SettingItem, "id" | "control"> | null | undefined,
  val: SettingValue | null | undefined
): string {
  if (!val) return "—";
  if (!item) return formatSettingValue(val);
  if (item.id === "system.display_brightness_content") {
    return tx("内容自适应亮度由显示驱动决定，应用内仅探测，不能直接开关。");
  }
  if (item.id === "network.wifi_uri" && val.type === "string") {
    const action = wifiActionLabel(val.value);
    if (action !== null) return action;
  }
  if (val.type === "string" || val.type === "int") {
    const raw = String(val.value).trim();
    if (item.id === "system.power_plan" || item.id === "system.power_plan_custom") {
      const mode = POWER_MODE_LABELS[raw.toLowerCase()];
      if (mode) return tx(mode);
    }
    if (item.control.kind === "select") {
      const opt = item.control.options.find((o) => o.value === raw);
      if (opt) return locOptionLabel(opt);
    }
    if (/timeout/i.test(item.id) && /^\d+$/.test(raw)) {
      const n = Number(raw);
      if (n === 0) return tx("从不");
      if (n >= 60 && n % 60 === 0) return String(n / 60) + " " + tx("小时");
      return String(n) + " " + tx("分钟");
    }
    if (val.type === "string" && PLACEHOLDER_READS.has(raw.toLowerCase())) {
      return tx("尚未读取");
    }
  }
  return formatSettingValue(val);
}

export interface SettingItem {
  id: string;
  title_zh: string;
  title_en: string;
  description_zh: string;
  category: SettingCategory;
  subcategory_zh: string;
  subcategory_en: string;
  pinyin: string;
  pinyin_initials: string;
  aliases: string[];
  tags: string[];
  ms_settings_uri: string | null;
  status: ImplementationStatus;
  risk_level: RiskLevel;
  permission_scope: PermissionScope;
  recoverable: boolean;
  advanced_only: boolean;
  control: SettingControl;
  default_value: SettingValue;
  registry_or_api_hint: string;
  notes_zh: string | null;
  value_source_hint_zh?: string | null;
  requires_restart?: boolean;
  policy_may_lock?: boolean;
}

export interface SettingDetail {
  item: SettingItem;
  current_value: SettingValue;
  provider_mode: ProviderMode;
  is_favorite: boolean;
  last_modified: string | null;
}

export interface CategorySummary {
  category: SettingCategory;
  id: string;
  title_zh: string;
  title_en: string;
  description_zh: string;
  total_count: number;
  native_count: number;
  app_preference_count?: number;
  managed_count: number;
  uri_count: number;
  read_only_count: number;
  planned_count: number;
  unsupported_count?: number;
}

export interface IntegrationStatus {
  win_i_hotkey_enabled: boolean;
  protocol_registered: boolean;
  start_menu_pinned: boolean;
  taskbar_pinned: boolean;
  desktop_shortcut: boolean;
  auto_start_tray: boolean;
  system_settings_intact: boolean;
  explanation_zh: string;
}

export interface AppStateSnapshot {
  mode: AppMode;
  provider_mode: ProviderMode;
  favorites: string[];
  recent_ids: string[];
  search_history: string[];
  categories: CategorySummary[];
  total_settings: number;
  snapshot_count: number;
  audit_count: number;
  integration_status: IntegrationStatus;
}

export interface SearchHit {
  item: SettingItem;
  score: number;
  matched_by: string[];
  current_value?: SettingValue | null;
  value_source_hint_zh?: string | null;
  requires_restart?: boolean;
}

export interface SearchResponse {
  query: string;
  hits: SearchHit[];
  total_matched: number;
  elapsed_us: number;
}

export interface PlannedChange {
  setting_id: string;
  title_zh: string;
  previous_value: SettingValue;
  target_value: SettingValue;
  risk_level: RiskLevel;
  permission_scope: PermissionScope;
  recoverable: boolean;
  registry_or_api_hint: string;
}

export interface OperationPlan {
  plan_id: string;
  created_at: string;
  stage: string;
  summary_zh: string;
  changes: PlannedChange[];
  highest_risk: RiskLevel;
  requires_admin: boolean;
  requires_snapshot: boolean;
  requires_double_confirm: boolean;
  double_confirm_phrase: string | null;
  pre_snapshot_id: string | null;
  warnings: string[];
  provider_mode: ProviderMode;
  simulate_failure: boolean;
}

export interface AppliedChange {
  setting_id: string;
  previous_value: SettingValue;
  target_value: SettingValue;
  verified_value: SettingValue;
  matched: boolean;
}

export interface OperationResult {
  plan_id: string;
  executed_at: string;
  success: boolean;
  final_stage: string;
  pre_snapshot_id: string | null;
  applied_changes: AppliedChange[];
  rolled_back: boolean;
  rollback_verified: boolean;
  error_message: string | null;
  audit_entry_id: string;
}

export interface SnapshotSummary {
  id: string;
  name: string;
  description: string;
  trigger: string;
  created_at: string;
  provider_mode: ProviderMode;
  item_count: number;
  checksum_sha256: string;
  integrity_valid: boolean;
}

export interface SnapshotDiffEntry {
  setting_id: string;
  title_zh: string;
  category: SettingCategory | null;
  snapshot_value: SettingValue;
  current_value: SettingValue;
  recoverable: boolean;
  risk_level: RiskLevel;
}

export interface SnapshotDiff {
  snapshot_id: string;
  snapshot_name: string;
  compared_at: string;
  total_compared: number;
  changed_entries: SnapshotDiffEntry[];
  unchanged_count: number;
  integrity_valid: boolean;
}

export interface OperationHistoryEntry {
  id: string;
  timestamp: string;
  plan_id: string;
  setting_id: string;
  title_zh: string;
  previous_value: SettingValue;
  new_value: SettingValue;
  verified_value: SettingValue;
  risk_level: RiskLevel;
  success: boolean;
  rolled_back: boolean;
  restored_from_history: boolean;
  snapshot_id: string | null;
  provider_mode: ProviderMode;
  details_zh: string;
  restore_available?: boolean;
  restore_unavailable_reason_zh?: string | null;
}

export interface AuditEntry {
  id: string;
  timestamp: string;
  action: string;
  plan_id: string | null;
  setting_ids: string[];
  risk_level: RiskLevel;
  user_confirmed: boolean;
  double_confirmed: boolean;
  snapshot_id: string | null;
  success: boolean;
  rolled_back: boolean;
  provider_mode: ProviderMode;
  details: string;
}

export interface SystemOverview {
  hostname: string;
  os_name: string;
  os_version: string;
  kernel_version: string;
  cpu_brand: string;
  cpu_cores: number;
  cpu_threads?: number;
  cpu_usage_percent: number;
  memory_total_mb: number;
  memory_used_mb: number;
  memory_usage_percent: number;
  uptime_seconds: number;
  provider_mode: ProviderMode;
  is_elevated: boolean;
  disks: {
    name: string;
    mount_point: string;
    file_system: string;
    total_gb: number;
    available_gb: number;
    used_percent: number;
  }[];
  network_interfaces: {
    name: string;
    received_mb: number;
    transmitted_mb: number;
    mac_address: string;
  }[];
  security_health: {
    defender_status: string;
    firewall_status: string;
    uac_level: string;
    snapshot_count: number;
    last_snapshot_at: string | null;
  };
  integration_status: IntegrationStatus;
}

export interface AdvancedSnapshot {
  startups: {
    id: string;
    name: string;
    command: string;
    location: string;
    enabled: boolean;
    impact: string;
    publisher: string;
    can_toggle?: boolean;
    source?: string;
  }[];
  services: {
    name: string;
    display_name: string;
    status: string;
    start_type: string;
    risk_level: RiskLevel;
    description_zh: string;
  }[];
  processes: {
    pid: number;
    name: string;
    cpu_percent: number;
    memory_mb: number;
    status: string;
  }[];
  apps: {
    id: string;
    name: string;
    publisher: string;
    version: string;
    install_date: string;
    size_mb: number;
  }[];
  drivers: {
    name: string;
    provider: string;
    version: string;
    class_name: string;
    signed: boolean;
    signature_zh?: string;
    status: string;
  }[];
  provider_mode: ProviderMode;
}

export function formatSettingValue(val: SettingValue): string {
  switch (val.type) {
    case "bool":
      return val.value ? tx("开启") : tx("关闭");
    case "int":
      return String(val.value);
    case "string": {
      const summary = summarizeForDisplay(val.value);
      if (summary !== null) return summary;
      const labeled = labelWireValue(val.value);
      if (labeled !== val.value) return labeled;
      return txValue(val.value) || tx("（空）");
    }
    case "string_list":
      return val.value.join(", ");
    case "json":
      return JSON.stringify(val.value);
    case "none":
      return tx("未设置");
  }
}
