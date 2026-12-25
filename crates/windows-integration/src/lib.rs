pub mod sandbox;
#[cfg(windows)]
pub mod windows_native;
#[cfg(windows)]
mod windows_audio_com;
#[cfg(windows)]
mod windows_endpoints;
#[cfg(windows)]
mod windows_managed_ops;

use new_settings_catalog::SettingsCatalog;
use new_settings_domain::{
    AdvancedSnapshot, DomainError, IntegrationStatus, ProviderMode, SettingValue, SystemOverview,
};
use std::collections::BTreeMap;
use std::path::Path;

pub trait SystemProvider: Send + Sync {
    fn mode(&self) -> ProviderMode;
    fn read_setting(&self, setting_id: &str) -> Result<SettingValue, DomainError>;
    fn write_setting(&self, setting_id: &str, value: &SettingValue) -> Result<(), DomainError>;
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
    data_dir: &Path,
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
