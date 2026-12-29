pub mod sandbox;
pub mod app_maintenance;
mod dns_profile;
pub use dns_profile::{parse_dns_profile, profile_from_summary, validate_ipv4 as validate_dns_ipv4, DnsProfileSpec};
pub mod history_restore;
mod fonts_format;
mod search_format;
mod disk_cleanup_format;
mod volume_mixer_format;
mod display_topology_format;
pub use volume_mixer_format::{format_mixer_summary, parse_mixer_sessions, MixerSession};
pub use display_topology_format::{parse_display_topology_summary, format_display_topology_summary, apply_topology_command_in_memory, layout_restore_commands, DisplayMonitor};
pub use search_format::{parse_search_index_lists, search_scope_url_from_path};
pub mod in_app_ops_format;
pub use fonts_format::{format_fonts_detailed_summary, format_fonts_installed_summary};
pub use disk_cleanup_format::{
    format_disk_cleanup_summary, format_disk_cleanup_v2_summary, parse_disk_cleanup_categories,
    DiskCleanupCategory,
};
#[cfg(windows)]
pub mod windows_native;
#[cfg(windows)]
pub mod win_i_hook;
#[cfg(windows)]
mod windows_audio_com;
#[cfg(windows)]
mod windows_radio_com;
mod windows_night_light;
mod directx_user_global_settings;
mod proxy_override_format;
pub mod powercfg_cache;
pub mod system_overview_format;
pub mod advanced_inventory;
pub mod shell_icon;
mod windows_tethering;
#[cfg(windows)]
mod windows_endpoints;
#[cfg(windows)]
mod windows_managed_ops;
#[cfg(windows)]
pub mod windows_in_app_ops;
#[cfg(windows)]
mod windows_accessibility;
#[cfg(windows)]
mod windows_taskbar_desktop;

use new_settings_catalog::SettingsCatalog;
use new_settings_domain::{
    AdvancedSnapshot, DomainError, IntegrationStatus, ProviderMode, SettingValue, SystemOverview,
};
use std::collections::BTreeMap;
use std::path::Path;

pub trait SystemProvider: Send + Sync {
    fn mode(&self) -> ProviderMode;
    fn read_setting(&self, setting_id: &str) -> Result<SettingValue, DomainError>;
    /// Fast non-blocking read used for bulk startup & search. Returns `Ok(None)`
    /// for uncached slow external-process probes instead of spawning subprocesses.
    fn read_setting_fast(&self, setting_id: &str) -> Result<Option<SettingValue>, DomainError> {
        self.read_setting(setting_id).map(Some)
    }
    fn write_setting(&self, setting_id: &str, value: &SettingValue) -> Result<(), DomainError>;
    /// Whether the underlying OS/registry value currently exists (as opposed to falling back to an implicit default).
    fn value_exists(&self, _setting_id: &str) -> Result<bool, DomainError> {
        Ok(true)
    }
    /// Delete the underlying OS/registry value so Windows reverts to its unconfigured default
    /// (critical for Group Policy `Policies` keys so "managed by your organization" disappears).
    fn delete_setting_value(&self, setting_id: &str) -> Result<(), DomainError> {
        Err(DomainError::OperationNotPermitted(
            setting_id.to_string(),
            "当前提供程序不支持删除该设置项的底层注册表值".to_string(),
        ))
    }
    fn read_all_recoverable(
        &self,
        catalog: &SettingsCatalog,
    ) -> Result<BTreeMap<String, SettingValue>, DomainError>;
    fn open_ms_settings_uri(&self, uri: &str) -> Result<String, DomainError>;
    fn system_overview(
        &self,
        snapshot_count: usize,
        last_snapshot_at: Option<chrono::DateTime<chrono::Utc>>,
    ) -> SystemOverview;
    fn integration_status(&self) -> IntegrationStatus;
    fn advanced_snapshot(&self) -> AdvancedSnapshot;
    fn set_startup_enabled(&self, id: &str, enabled: bool) -> Result<(), DomainError>;
}

pub fn create_default_provider(
    #[cfg_attr(windows, allow(unused_variables))] data_dir: &Path,
    catalog: &SettingsCatalog,
) -> Result<Box<dyn SystemProvider>, DomainError> {
    #[cfg(windows)]
    {
        Ok(Box::new(windows_native::WindowsNativeProvider::new(catalog)?))
    }
    #[cfg(not(windows))]
    {
        Ok(Box::new(sandbox::SandboxProvider::new(data_dir, catalog)?))
    }
}

/// Settings whose value is a command (create, refresh, enable:<id>, ...).
/// Their read-back is a live status summary or a constant, not the command,
/// so post-write verification must not require read-back == command.
pub fn is_command_setting(setting_id: &str) -> bool {
    matches!(
        setting_id,
        "system.system_restore"
            | "devices.device_manager"
            | "devices.printers_add_by_ip"
            | "apps.installed_apps_uri"
            | "update.windows_update_uri"
            | "apps.optional_features"
            | "privacy.windows_security_uri"
            | "update.pause_restore"
            | "system.recovery_advanced_startup"
            | "personalization.fonts_folder"
            | "network.advanced_sharing"
            | "network.adapter_advanced"
            | "privacy.search_windows"
            | "network.wifi_uri"
            | "network.vpn_uri"
            | "devices.bluetooth_uri"
            | "devices.printers_uri"
            | "apps.default_apps_uri"
            | "system.sound_endpoints"
            | "system.sound_volume_mixer"
            | "system.display_topology"
            | "advanced.flush_dns_cache"
            | "advanced.restart_explorer"
            | "advanced.cleanmgr"
            | "update.optional_updates"
            | "system.recovery_reset"
            | "personalization.taskbar_corner_overflow"
            | "apps.video_playback"
            | "accounts.other_users"
            | "network.metered_connection"
            | "system.battery_saver"
            | "network.ethernet_uri"
            | "network.dns_profile"
            | "network.dns_custom"
            | "network.dialup_uri"
            | "devices.connected_devices"
            | "time.language_features"
            | "accessibility.voice_uri"
            | "accessibility.eye_control"
            | "system.computer_name"
            | "apps.app_execution_aliases"
            | "apps.windows_features"
            | "accessibility.keyboard_page"
            | "system.user_profiles"
            | "personalization.fonts_installed"
            | "system.focus_session_duration"
            | "gaming.xbox_networking"
            | "system.troubleshoot"
            | "apps.startup_impact_view"
    )
}

/// The old UI placeholder "executed_<timestamp>" is never a valid command.
pub fn is_placeholder_executed_value(value: &SettingValue) -> bool {
    matches!(value, SettingValue::String(s) if s.trim().starts_with("executed_"))
}

/// Create a `std::process::Command` with `CREATE_NO_WINDOW` on Windows so
/// background CLI tools never flash a CMD / PowerShell console window.
pub fn hidden_command(program: impl AsRef<std::ffi::OsStr>) -> std::process::Command {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut cmd = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Settings backed by Windows Group Policy (`Policies`) registry keys.
pub fn is_policy_registry_setting(setting_id: &str) -> bool {
    matches!(
        setting_id,
        "privacy.activity_history"
            | "privacy.diagnostic_level"
            | "system.recycle_confirm_delete"
            | "accounts.signin_info_restart"
            | "advanced.uac_prompt_policy"
    )
}
