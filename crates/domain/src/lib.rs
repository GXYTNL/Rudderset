use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

/// Honest implementation status for every setting item.
/// Never disguise a URI jump as Native.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImplementationStatus {
    /// Implemented via supported Windows APIs / registry with read-before-write & verify-after-write.
    Native,
    /// Rudderset-only preference (HKCU\\Software\\Rudderset or app config). Not a Windows setting.
    AppPreference,
    /// Controlled via structured management workflow (e.g. Windows services, startup entries, integration hooks).
    Managed,
    /// Opens the corresponding native Windows Settings page via ms-settings: URI.
    Uri,
    /// Read-only inspection / telemetry; cannot be mutated here.
    ReadOnly,
    /// Not supported on the current OS/edition/environment.
    Unsupported,
    /// Planned for a future phase; not yet implemented.
    Planned,
}

/// Risk tier governing mandatory safety workflow & user confirmation rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// Required permission scope for reading or modifying a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PermissionScope {
    ReadOnly,
    User,
    Admin,
    System,
}

/// Application user mode.
/// IMPORTANT: Advanced mode NEVER auto-elevates privileges or skips confirmations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppMode {
    #[default]
    Standard,
    Advanced,
}

/// All 11 Windows 11 settings categories plus Advanced Management & Integration Center.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingCategory {
    System,
    BluetoothAndDevices,
    NetworkAndInternet,
    Personalization,
    Apps,
    Accounts,
    TimeAndLanguage,
    Gaming,
    Accessibility,
    PrivacyAndSecurity,
    WindowsUpdate,
    AdvancedManagement,
    IntegrationCenter,
}

impl SettingCategory {
    pub fn all() -> &'static [SettingCategory] {
        &[
            SettingCategory::System,
            SettingCategory::BluetoothAndDevices,
            SettingCategory::NetworkAndInternet,
            SettingCategory::Personalization,
            SettingCategory::Apps,
            SettingCategory::Accounts,
            SettingCategory::TimeAndLanguage,
            SettingCategory::Gaming,
            SettingCategory::Accessibility,
            SettingCategory::PrivacyAndSecurity,
            SettingCategory::WindowsUpdate,
            SettingCategory::AdvancedManagement,
            SettingCategory::IntegrationCenter,
        ]
    }

    pub fn id(&self) -> &'static str {
        match self {
            SettingCategory::System => "system",
            SettingCategory::BluetoothAndDevices => "bluetooth_and_devices",
            SettingCategory::NetworkAndInternet => "network_and_internet",
            SettingCategory::Personalization => "personalization",
            SettingCategory::Apps => "apps",
            SettingCategory::Accounts => "accounts",
            SettingCategory::TimeAndLanguage => "time_and_language",
            SettingCategory::Gaming => "gaming",
            SettingCategory::Accessibility => "accessibility",
            SettingCategory::PrivacyAndSecurity => "privacy_and_security",
            SettingCategory::WindowsUpdate => "windows_update",
            SettingCategory::AdvancedManagement => "advanced_management",
            SettingCategory::IntegrationCenter => "integration_center",
        }
    }

    pub fn title_zh(&self) -> &'static str {
        match self {
            SettingCategory::System => "系统",
            SettingCategory::BluetoothAndDevices => "蓝牙和设备",
            SettingCategory::NetworkAndInternet => "网络和 Internet",
            SettingCategory::Personalization => "个性化",
            SettingCategory::Apps => "应用",
            SettingCategory::Accounts => "账户",
            SettingCategory::TimeAndLanguage => "时间和语言",
            SettingCategory::Gaming => "游戏",
            SettingCategory::Accessibility => "辅助功能",
            SettingCategory::PrivacyAndSecurity => "隐私和安全",
            SettingCategory::WindowsUpdate => "Windows 更新",
            SettingCategory::AdvancedManagement => "高级系统管理",
            SettingCategory::IntegrationCenter => "一键替代 Win11 设置",
        }
    }

    pub fn title_en(&self) -> &'static str {
        match self {
            SettingCategory::System => "System",
            SettingCategory::BluetoothAndDevices => "Bluetooth & devices",
            SettingCategory::NetworkAndInternet => "Network & internet",
            SettingCategory::Personalization => "Personalization",
            SettingCategory::Apps => "Apps",
            SettingCategory::Accounts => "Accounts",
            SettingCategory::TimeAndLanguage => "Time & language",
            SettingCategory::Gaming => "Gaming",
            SettingCategory::Accessibility => "Accessibility",
            SettingCategory::PrivacyAndSecurity => "Privacy & security",
            SettingCategory::WindowsUpdate => "Windows Update",
            SettingCategory::AdvancedManagement => "Advanced Management",
            SettingCategory::IntegrationCenter => "Win11 Integration Center",
        }
    }

    pub fn description_zh(&self) -> &'static str {
        match self {
            SettingCategory::System => "显示、声音、通知、专注、电源、存储、激活、恢复、疑难解答、剪贴板、多任务与系统信息",
            SettingCategory::BluetoothAndDevices => "鼠标、键盘、打印机、触控板、蓝牙与 USB 设备",
            SettingCategory::NetworkAndInternet => "网络适配器、DNS、代理、VPN 与连接状态",
            SettingCategory::Personalization => "深浅色主题、强调色、透明效果、任务栏与视觉动画",
            SettingCategory::Apps => "已安装应用、启动项、默认应用与可选功能",
            SettingCategory::Accounts => "用户信息、登录选项、家庭与其他用户",
            SettingCategory::TimeAndLanguage => "日期时间、区域格式、输入法与语言",
            SettingCategory::Gaming => "游戏模式、Game Bar 与图形性能",
            SettingCategory::Accessibility => "视觉缩放、高对比度、字幕与交互辅助",
            SettingCategory::PrivacyAndSecurity => "Windows 安全中心、广告 ID、诊断数据与设备权限",
            SettingCategory::WindowsUpdate => "更新状态、活动时间、传递优化与历史记录",
            SettingCategory::AdvancedManagement => "系统监控、启动项、服务、进程、磁盘、网络、驱动与软件管理",
            SettingCategory::IntegrationCenter => "修改前预览，失败可恢复：接管 Win+I、协议注册、开始菜单快捷方式与还原默认",
        }
    }
}

/// Control type rendered in the UI for a setting item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SettingControl {
    Toggle,
    Select { options: Vec<SelectOption> },
    Range { min: i64, max: i64, step: i64, unit: String },
    Text { placeholder: String },
    Action { action_label: String },
    UriLink,
    ReadOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOption {
    pub value: String,
    pub label_zh: String,
    pub label_en: String,
}

/// Typed setting value stored in provider state, snapshots, and operation plans.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum SettingValue {
    Bool(bool),
    Int(i64),
    String(String),
    StringList(Vec<String>),
    Json(serde_json::Value),
    None,
}

impl SettingValue {
    pub fn display_human(&self) -> String {
        match self {
            SettingValue::Bool(true) => "开启 (true)".to_string(),
            SettingValue::Bool(false) => "关闭 (false)".to_string(),
            SettingValue::Int(v) => v.to_string(),
            SettingValue::String(s) => s.clone(),
            SettingValue::StringList(list) => list.join(", "),
            SettingValue::Json(v) => v.to_string(),
            SettingValue::None => "未设置".to_string(),
        }
    }
}

/// Canonical metadata for a setting item in the catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingItem {
    pub id: String,
    pub title_zh: String,
    pub title_en: String,
    pub description_zh: String,
    pub category: SettingCategory,
    pub subcategory_zh: String,
    pub subcategory_en: String,
    pub pinyin: String,
    pub pinyin_initials: String,
    pub aliases: Vec<String>,
    pub tags: Vec<String>,
    pub ms_settings_uri: Option<String>,
    pub status: ImplementationStatus,
    pub risk_level: RiskLevel,
    pub permission_scope: PermissionScope,
    pub recoverable: bool,
    pub advanced_only: bool,
    pub control: SettingControl,
    pub default_value: SettingValue,
    pub registry_or_api_hint: String,
    pub notes_zh: Option<String>,
    /// Where the effective value may come from (user / policy / default), when knowable.
    #[serde(default)]
    pub value_source_hint_zh: Option<String>,
    /// Whether changing this setting typically needs a sign-out or reboot.
    #[serde(default)]
    pub requires_restart: bool,
    /// Whether group policy / MDM may lock this setting.
    #[serde(default)]
    pub policy_may_lock: bool,
}

/// Live setting state combining catalog definition with current value from provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingDetail {
    pub item: SettingItem,
    pub current_value: SettingValue,
    pub provider_mode: ProviderMode,
    pub is_favorite: bool,
    pub last_modified: Option<DateTime<Utc>>,
}

/// Explicitly indicates whether data comes from real Windows 11 APIs or the Linux/test Sandbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderMode {
    WindowsNative,
    SandboxSimulation,
}

/// Category summary with item counts and honest status breakdown.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategorySummary {
    pub category: SettingCategory,
    pub id: String,
    pub title_zh: String,
    pub title_en: String,
    pub description_zh: String,
    pub total_count: usize,
    pub native_count: usize,
    #[serde(default)]
    pub app_preference_count: usize,
    pub managed_count: usize,
    pub uri_count: usize,
    pub read_only_count: usize,
    pub planned_count: usize,
    #[serde(default)]
    pub unsupported_count: usize,
}

/// Workflow state machine phases for every mutating operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WorkflowStage {
    Discover,
    Validate,
    Snapshot,
    Preview,
    UserConfirm,
    Execute,
    Verify,
    Commit,
    Rollback,
    VerifyRollback,
    ReportError,
}

/// Single change item inside an OperationPlan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedChange {
    pub setting_id: String,
    pub title_zh: String,
    pub previous_value: SettingValue,
    #[serde(default)]
    pub previous_value_absent: bool,
    pub target_value: SettingValue,
    #[serde(default)]
    pub delete_on_apply: bool,
    pub risk_level: RiskLevel,
    pub permission_scope: PermissionScope,
    pub recoverable: bool,
    pub registry_or_api_hint: String,
}

/// Previewed, pending operation plan awaiting explicit user confirmation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationPlan {
    pub plan_id: String,
    pub created_at: DateTime<Utc>,
    pub stage: WorkflowStage,
    pub summary_zh: String,
    pub changes: Vec<PlannedChange>,
    pub highest_risk: RiskLevel,
    pub requires_admin: bool,
    pub requires_snapshot: bool,
    pub requires_double_confirm: bool,
    pub double_confirm_phrase: Option<String>,
    pub pre_snapshot_id: Option<String>,
    pub warnings: Vec<String>,
    pub provider_mode: ProviderMode,
    pub simulate_failure: bool,
}

/// Final result of executing (or rolling back) an OperationPlan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationResult {
    pub plan_id: String,
    pub executed_at: DateTime<Utc>,
    pub success: bool,
    pub final_stage: WorkflowStage,
    pub pre_snapshot_id: Option<String>,
    pub applied_changes: Vec<AppliedChange>,
    pub rolled_back: bool,
    pub rollback_verified: bool,
    pub error_message: Option<String>,
    pub audit_entry_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedChange {
    pub setting_id: String,
    pub previous_value: SettingValue,
    #[serde(default)]
    pub previous_value_absent: bool,
    pub target_value: SettingValue,
    #[serde(default)]
    pub deleted: bool,
    pub verified_value: SettingValue,
    pub matched: bool,
}

/// Snapshot metadata and captured state for Configuration Versioning.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: String,
    pub name: String,
    pub description: String,
    pub trigger: SnapshotTrigger,
    pub created_at: DateTime<Utc>,
    pub provider_mode: ProviderMode,
    pub schema_version: u32,
    pub checksum_sha256: String,
    pub values: BTreeMap<String, SettingValue>,
    pub non_recoverable_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapshotTrigger {
    Manual,
    PreOperation,
    PreRestore,
    IntegrationBackup,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub trigger: SnapshotTrigger,
    pub created_at: DateTime<Utc>,
    pub provider_mode: ProviderMode,
    pub item_count: usize,
    pub checksum_sha256: String,
    pub integrity_valid: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiffEntry {
    pub setting_id: String,
    pub title_zh: String,
    pub category: Option<SettingCategory>,
    pub snapshot_value: SettingValue,
    pub current_value: SettingValue,
    pub recoverable: bool,
    pub risk_level: RiskLevel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiff {
    pub snapshot_id: String,
    pub snapshot_name: String,
    pub compared_at: DateTime<Utc>,
    pub total_compared: usize,
    pub changed_entries: Vec<SnapshotDiffEntry>,
    pub unchanged_count: usize,
    pub integrity_valid: bool,
}

/// One recorded setting change in the dedicated operation history.
/// Separate from the append-only audit trail so users can restore mistaken edits.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationHistoryEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub plan_id: String,
    pub setting_id: String,
    pub title_zh: String,
    pub previous_value: SettingValue,
    #[serde(default)]
    pub previous_value_absent: bool,
    pub new_value: SettingValue,
    pub verified_value: SettingValue,
    pub risk_level: RiskLevel,
    pub success: bool,
    pub rolled_back: bool,
    pub restored_from_history: bool,
    pub snapshot_id: Option<String>,
    pub provider_mode: ProviderMode,
    pub details_zh: String,
    /// Filled when history is listed. False means the record stays, but restore is not offered.
    #[serde(default = "default_restore_available")]
    pub restore_available: bool,
    #[serde(default)]
    pub restore_unavailable_reason_zh: Option<String>,
}

fn default_restore_available() -> bool {
    true
}

/// Structured append-only audit log entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub action: String,
    pub plan_id: Option<String>,
    pub setting_ids: Vec<String>,
    pub risk_level: RiskLevel,
    pub user_confirmed: bool,
    pub double_confirmed: bool,
    pub snapshot_id: Option<String>,
    pub success: bool,
    pub rolled_back: bool,
    pub provider_mode: ProviderMode,
    pub details: String,
}

/// Real-time system overview & hardware metrics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemOverview {
    pub hostname: String,
    pub os_name: String,
    pub os_version: String,
    pub kernel_version: String,
    pub cpu_brand: String,
    pub cpu_cores: usize,
    /// Logical processors (threads). Defaults to 0 for older payloads.
    #[serde(default)]
    pub cpu_threads: usize,
    pub cpu_usage_percent: f32,
    pub memory_total_mb: u64,
    pub memory_used_mb: u64,
    pub memory_usage_percent: f32,
    pub uptime_seconds: u64,
    pub provider_mode: ProviderMode,
    pub is_elevated: bool,
    pub disks: Vec<DiskInfo>,
    pub network_interfaces: Vec<NetworkInterfaceInfo>,
    pub security_health: SecurityHealthSummary,
    pub integration_status: IntegrationStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_gb: f64,
    pub available_gb: f64,
    pub used_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterfaceInfo {
    pub name: String,
    pub received_mb: f64,
    pub transmitted_mb: f64,
    pub mac_address: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityHealthSummary {
    pub defender_status: String,
    pub firewall_status: String,
    pub uac_level: String,
    pub snapshot_count: usize,
    pub last_snapshot_at: Option<DateTime<Utc>>,
}

/// Safe, reversible Windows 11 Settings replacement / integration state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntegrationStatus {
    pub win_i_hotkey_enabled: bool,
    pub protocol_registered: bool,
    pub start_menu_pinned: bool,
    pub taskbar_pinned: bool,
    pub desktop_shortcut: bool,
    pub auto_start_tray: bool,
    pub system_settings_intact: bool,
    pub explanation_zh: String,
}

/// Advanced Management live records.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupItem {
    pub id: String,
    pub name: String,
    pub command: String,
    pub location: String,
    pub enabled: bool,
    pub impact: String,
    pub publisher: String,
    /// When false, the UI shows the row as read-only (e.g. scheduled tasks).
    #[serde(default = "default_startup_can_toggle")]
    pub can_toggle: bool,
    /// run | folder | startup_task | scheduled_task
    #[serde(default)]
    pub source: String,
}

fn default_startup_can_toggle() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceItem {
    pub name: String,
    pub display_name: String,
    pub status: String,
    pub start_type: String,
    pub risk_level: RiskLevel,
    pub description_zh: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessItem {
    pub pid: u32,
    pub name: String,
    pub cpu_percent: f32,
    pub memory_mb: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledAppItem {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub install_date: String,
    pub size_mb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriverItem {
    pub name: String,
    pub provider: String,
    pub version: String,
    pub class_name: String,
    pub signed: bool,
    /// Honest signature label: 已签名 / 未签名 / 未知. Empty when produced by older code.
    #[serde(default)]
    pub signature_zh: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedSnapshot {
    pub startups: Vec<StartupItem>,
    pub services: Vec<ServiceItem>,
    pub processes: Vec<ProcessItem>,
    pub apps: Vec<InstalledAppItem>,
    pub drivers: Vec<DriverItem>,
    pub provider_mode: ProviderMode,
}

/// Domain error type.
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("setting not found: {0}")]
    SettingNotFound(String),
    #[error("operation not permitted on setting '{0}': {1}")]
    OperationNotPermitted(String, String),
    #[error("validation failed: {0}")]
    ValidationFailed(String),
    #[error("confirmation required: {0}")]
    ConfirmationRequired(String),
    #[error("plan not found or expired: {0}")]
    PlanNotFound(String),
    #[error("snapshot not found: {0}")]
    SnapshotNotFound(String),
    #[error("operation history entry not found: {0}")]
    HistoryNotFound(String),
    #[error("snapshot integrity check failed: {0}")]
    IntegrityError(String),
    #[error("provider execution error: {0}")]
    ProviderError(String),
    #[error("storage error: {0}")]
    StorageError(String),
}
