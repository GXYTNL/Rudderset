use new_settings_audit_log::{AuditLogStore, OperationHistoryStore};
use new_settings_catalog::SettingsCatalog;
use new_settings_config_versioning::SnapshotManager;
use new_settings_domain::{OperationHistoryEntry, 
    AdvancedSnapshot, AppMode, AuditEntry, CategorySummary, DomainError, IntegrationStatus,
    OperationPlan, OperationResult, ProviderMode, SettingCategory, SettingDetail, SettingValue,
    SnapshotDiff, SnapshotSummary, SnapshotTrigger, SystemOverview,
};
use new_settings_operation_engine::{OperationEngine, ProposedChange};
use new_settings_search_engine::{SearchEngine, SearchQuery, SearchResponse};
use new_settings_windows_integration::{create_default_provider, SystemProvider};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppPreferences {
    pub mode: AppMode,
    pub favorites: BTreeSet<String>,
    pub recent_ids: Vec<String>,
    pub search_history: Vec<String>,
}

impl Default for AppPreferences {
    fn default() -> Self {
        let mut favorites = BTreeSet::new();
        favorites.insert("personalization.app_theme".into());
        favorites.insert("personalization.taskbar_alignment".into());
        favorites.insert("integration.protocol_handler".into());
        favorites.insert("gaming.game_mode".into());
        Self {
            mode: AppMode::Standard,
            favorites,
            recent_ids: Vec::new(),
            search_history: vec![
                "深色模式".into(),
                "一键替代".into(),
                "rwldq".into(),
                "游戏模式".into(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStateSnapshot {
    pub mode: AppMode,
    pub provider_mode: ProviderMode,
    pub favorites: Vec<String>,
    pub recent_ids: Vec<String>,
    pub search_history: Vec<String>,
    pub categories: Vec<CategorySummary>,
    pub total_settings: usize,
    pub snapshot_count: usize,
    pub audit_count: usize,
    pub integration_status: IntegrationStatus,
}

pub struct AppCore {
    pub catalog: SettingsCatalog,
    pub snapshots: SnapshotManager,
    pub audit: AuditLogStore,
    pub history: OperationHistoryStore,
    pub engine: OperationEngine,
    pub provider: Box<dyn SystemProvider>,
    prefs_file: PathBuf,
    prefs: RwLock<AppPreferences>,
}

impl AppCore {
    pub fn new<P: AsRef<Path>>(data_dir: P) -> Result<Self, DomainError> {
        let data_dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(&data_dir)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;

        let catalog = SettingsCatalog::new();
        let snapshots = SnapshotManager::new(data_dir.join("snapshots"))?;
        let audit = AuditLogStore::new(data_dir.join("audit"))?;
        let history = OperationHistoryStore::new(data_dir.join("operation-history"))?;
        let engine = OperationEngine::new();
        let provider = create_default_provider(&data_dir, &catalog)?;

        let prefs_file = data_dir.join("preferences.json");
        let prefs = if prefs_file.exists() {
            fs::read_to_string(&prefs_file)
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_default()
        } else {
            AppPreferences::default()
        };

        let core = Self {
            catalog,
            snapshots,
            audit,
            history,
            engine,
            provider,
            prefs_file,
            prefs: RwLock::new(prefs),
        };

        // Ensure an initial baseline snapshot exists for instant rollback safety
        if core.snapshots.list_summaries()?.is_empty() {
            let _ = core.create_manual_snapshot(
                "初始系统基线快照".to_string(),
                "首次启动 Rudderset 时自动捕获的配置基线".to_string(),
            );
        }

        Ok(core)
    }

    fn save_prefs(&self, prefs: &AppPreferences) {
        if let Ok(json) = serde_json::to_string_pretty(prefs) {
            let _ = fs::write(&self.prefs_file, json);
        }
    }

    pub fn get_app_state(&self) -> Result<AppStateSnapshot, DomainError> {
        let prefs = self.prefs.read().map_err(|_| DomainError::ProviderError("lock".into()))?;
        let snaps = self.snapshots.list_summaries()?;
        let logs = self.audit.list_recent(200)?;
        Ok(AppStateSnapshot {
            mode: prefs.mode,
            provider_mode: self.provider.mode(),
            favorites: prefs.favorites.iter().cloned().collect(),
            recent_ids: prefs.recent_ids.clone(),
            search_history: prefs.search_history.clone(),
            categories: self.catalog.category_summaries_for_mode(Some(prefs.mode == AppMode::Standard)),
            total_settings: self.catalog.all().iter().filter(|i| !(prefs.mode == AppMode::Standard && i.advanced_only)).count(),
            snapshot_count: snaps.len(),
            audit_count: logs.len(),
            integration_status: self.provider.integration_status(),
        })
    }

    pub fn set_app_mode(&self, mode: AppMode) -> Result<AppMode, DomainError> {
        let mut prefs = self.prefs.write().map_err(|_| DomainError::ProviderError("lock".into()))?;
        prefs.mode = mode;
        self.save_prefs(&prefs);
        Ok(mode)
    }

    pub fn toggle_favorite(&self, setting_id: &str) -> Result<bool, DomainError> {
        if self.catalog.get(setting_id).is_none() {
            return Err(DomainError::SettingNotFound(setting_id.to_string()));
        }
        let mut prefs = self.prefs.write().map_err(|_| DomainError::ProviderError("lock".into()))?;
        let now_fav = if prefs.favorites.contains(setting_id) {
            prefs.favorites.remove(setting_id);
            false
        } else {
            prefs.favorites.insert(setting_id.to_string());
            true
        };
        self.save_prefs(&prefs);
        Ok(now_fav)
    }

    pub fn search_settings(&self, mut query: SearchQuery) -> Result<SearchResponse, DomainError> {
        {
            let mut prefs = self.prefs.write().map_err(|_| DomainError::ProviderError("lock".into()))?;
            query.mode = prefs.mode;
            let trimmed = query.text.trim().to_string();
            if trimmed.chars().count() >= 2 && !prefs.search_history.contains(&trimmed) {
                prefs.search_history.insert(0, trimmed);
                prefs.search_history.truncate(12);
                self.save_prefs(&prefs);
            }
        }
        let mut response = SearchEngine::search(&self.catalog, &query);
        for hit in &mut response.hits {
            hit.current_value = self.provider.read_setting_fast(&hit.item.id).ok().flatten();
            hit.value_source_hint_zh = hit.item.value_source_hint_zh.clone();
            hit.requires_restart = hit.item.requires_restart;
        }
        Ok(response)
    }

    pub fn list_settings_by_category(
        &self,
        category: Option<SettingCategory>,
    ) -> Result<Vec<SettingDetail>, DomainError> {
        let prefs = self.prefs.read().map_err(|_| DomainError::ProviderError("lock".into()))?;
        let items: Vec<_> = match category {
            Some(c) => self.catalog.by_category(c),
            None => self.catalog.all().iter().collect(),
        };

        let mut details = Vec::new();
        let fast_bulk = category.is_none();
        for item in items {
            if prefs.mode == AppMode::Standard && item.advanced_only {
                continue;
            }
            let current_value = if fast_bulk {
                self.provider
                    .read_setting_fast(&item.id)
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| item.default_value.clone())
            } else {
                self.provider
                    .read_setting(&item.id)
                    .unwrap_or_else(|_| item.default_value.clone())
            };
            details.push(SettingDetail {
                item: item.clone(),
                current_value,
                provider_mode: self.provider.mode(),
                is_favorite: prefs.favorites.contains(&item.id),
                last_modified: None,
            });
        }
        Ok(details)
    }

    pub fn get_setting_detail(&self, setting_id: &str) -> Result<SettingDetail, DomainError> {
        let item = self
            .catalog
            .get(setting_id)
            .ok_or_else(|| DomainError::SettingNotFound(setting_id.to_string()))?;
        let current_value = self.provider.read_setting(&item.id)?;
        let prefs = self.prefs.read().map_err(|_| DomainError::ProviderError("lock".into()))?;
        Ok(SettingDetail {
            item: item.clone(),
            current_value,
            provider_mode: self.provider.mode(),
            is_favorite: prefs.favorites.contains(&item.id),
            last_modified: None,
        })
    }

    pub fn create_operation_plan(
        &self,
        setting_id: &str,
        target_value: SettingValue,
        simulate_failure: bool,
    ) -> Result<OperationPlan, DomainError> {
        let item = self
            .catalog
            .get(setting_id)
            .ok_or_else(|| DomainError::SettingNotFound(setting_id.to_string()))?;
        self.engine.create_plan(
            &self.catalog,
            self.provider.as_ref(),
            format!("修改「{}」", item.title_zh),
            vec![ProposedChange {
                setting_id: setting_id.to_string(),
                target_value,
                delete_on_apply: false,
            }],
            simulate_failure,
        )
    }

    /// One-click Win11 Settings safe replacement plan (or one-click restore to default).
    pub fn create_one_click_integration_plan(&self, enable_all: bool) -> Result<OperationPlan, DomainError> {
        let ids = [
            "integration.win_i_hotkey",
            "integration.protocol_handler",
            "integration.auto_start_tray",
            "integration.start_menu_pin",
        ];
        let proposals = ids
            .iter()
            .map(|id| ProposedChange {
                setting_id: (*id).to_string(),
                target_value: SettingValue::Bool(enable_all),
                delete_on_apply: false,
            })
            .collect();
        let summary = if enable_all {
            "一键启用 Win11 设置安全替代方案（不修改 SystemSettings.exe）".to_string()
        } else {
            "一键还原 Windows 11 原生默认设置入口".to_string()
        };
        self.engine
            .create_plan(&self.catalog, self.provider.as_ref(), summary, proposals, false)
    }

    pub fn confirm_and_execute_plan(
        &self,
        plan_id: &str,
        user_confirmed: bool,
        double_confirm_input: Option<&str>,
    ) -> Result<OperationResult, DomainError> {
        let result = self.engine.confirm_and_execute(
            plan_id,
            user_confirmed,
            double_confirm_input,
            &self.catalog,
            self.provider.as_ref(),
            &self.snapshots,
            &self.audit,
            &self.history,
        )?;
        if result.success {
            if let Ok(mut prefs) = self.prefs.write() {
                for ch in &result.applied_changes {
                    prefs.recent_ids.retain(|id| id != &ch.setting_id);
                    prefs.recent_ids.insert(0, ch.setting_id.clone());
                }
                prefs.recent_ids.truncate(10);
                self.save_prefs(&prefs);
            }
        }
        Ok(result)
    }

    pub fn list_snapshots(&self) -> Result<Vec<SnapshotSummary>, DomainError> {
        self.snapshots.list_summaries()
    }

    pub fn create_manual_snapshot(
        &self,
        name: String,
        description: String,
    ) -> Result<SnapshotSummary, DomainError> {
        let values = self.provider.read_all_recoverable(&self.catalog)?;
        let non_rec: Vec<String> = self
            .catalog
            .all()
            .iter()
            .filter(|i| !i.recoverable)
            .map(|i| i.id.clone())
            .collect();
        let snap = self.snapshots.create_snapshot(
            name,
            description,
            SnapshotTrigger::Manual,
            self.provider.mode(),
            values,
            non_rec,
        )?;
        Ok(SnapshotSummary {
            id: snap.id,
            name: snap.name,
            description: snap.description,
            trigger: snap.trigger,
            created_at: snap.created_at,
            provider_mode: snap.provider_mode,
            item_count: snap.values.len(),
            checksum_sha256: snap.checksum_sha256,
            integrity_valid: true,
        })
    }

    pub fn diff_snapshot(&self, snapshot_id: &str) -> Result<SnapshotDiff, DomainError> {
        let current = self.provider.read_all_recoverable(&self.catalog)?;
        self.snapshots
            .diff_against_current(snapshot_id, &current, &self.catalog)
    }

    pub fn plan_snapshot_restore(
        &self,
        snapshot_id: &str,
        selected_ids: Option<Vec<String>>,
    ) -> Result<OperationPlan, DomainError> {
        let diff = self.diff_snapshot(snapshot_id)?;
        let mut proposals = Vec::new();
        for entry in diff.changed_entries {
            if !entry.recoverable {
                continue;
            }
            // Snapshots store status summaries for command settings, not the command.
            // For a few reversible endpoints we can derive the command that returns
            // the machine to the snapshot summary (e.g. bluetooth power).
            if new_settings_windows_integration::is_command_setting(&entry.setting_id) {
                if let Some(cmd) = derive_snapshot_command_restore(
                    &entry.setting_id,
                    &entry.snapshot_value,
                    &entry.current_value,
                ) {
                    proposals.push(ProposedChange {
                        setting_id: entry.setting_id.clone(),
                        target_value: SettingValue::String(cmd),
                        delete_on_apply: false,
                    });
                }
                continue;
            }
            if let Some(ref filter) = selected_ids {
                if !filter.contains(&entry.setting_id) {
                    continue;
                }
            }
            proposals.push(ProposedChange {
                setting_id: entry.setting_id,
                target_value: entry.snapshot_value,
                delete_on_apply: false,
            });
        }
        if proposals.is_empty() {
            return Err(DomainError::ValidationFailed(
                "当前配置与该快照没有需要恢复的可恢复差异项".into(),
            ));
        }
        self.engine.create_plan(
            &self.catalog,
            self.provider.as_ref(),
            format!("从快照「{}」恢复 {} 项配置", diff.snapshot_name, proposals.len()),
            proposals,
            false,
        )
    }

    pub fn list_audit_logs(&self, limit: usize) -> Result<Vec<AuditEntry>, DomainError> {
        self.audit.list_recent(limit)
    }

    pub fn list_operation_history(
        &self,
        limit: usize,
    ) -> Result<Vec<OperationHistoryEntry>, DomainError> {
        let mut entries = self.history.list_recent(limit)?;
        for entry in &mut entries {
            let (available, reason) = new_settings_windows_integration::history_restore::restore_availability(
                &entry.setting_id,
                &entry.previous_value,
                &entry.new_value,
            );
            entry.restore_available = available && !entry.rolled_back && entry.success;
            entry.restore_unavailable_reason_zh = if entry.restore_available {
                None
            } else if entry.rolled_back {
                Some("该历史记录已回滚，无需再次恢复".into())
            } else if !entry.success {
                Some("该操作没有成功，不能从历史恢复".into())
            } else {
                reason
            };
        }
        Ok(entries)
    }

    /// Restore a single setting to the previous_value recorded in operation history.
    /// Goes through the normal safety workflow (plan → confirm → execute).
    pub fn plan_restore_from_history(
        &self,
        history_id: &str,
    ) -> Result<OperationPlan, DomainError> {
        let entry = self.history.get(history_id)?;
        if entry.rolled_back {
            return Err(DomainError::ValidationFailed(
                "该历史记录已回滚，无需再次恢复".into(),
            ));
        }
        if !entry.success {
            return Err(DomainError::ValidationFailed(
                "该操作没有成功，不能从历史恢复".into(),
            ));
        }
        use new_settings_windows_integration::history_restore::{
            plan_history_restore_with_absent, HistoryRestore,
        };
        match plan_history_restore_with_absent(
            &entry.setting_id,
            &entry.previous_value,
            entry.previous_value_absent,
            &entry.new_value,
        ) {
            HistoryRestore::PreviousValue => {
                self.create_operation_plan(&entry.setting_id, entry.previous_value, false)
            }
            HistoryRestore::DeleteValue => self.engine.create_plan(
                &self.catalog,
                self.provider.as_ref(),
                format!("恢复「{}」（删除原不存在的策略/注册表值）", entry.title_zh),
                vec![ProposedChange {
                    setting_id: entry.setting_id,
                    target_value: entry.previous_value,
                    delete_on_apply: true,
                }],
                false,
            ),
            HistoryRestore::Commands(commands) => {
                let proposals = commands
                    .into_iter()
                    .map(|(setting_id, command)| ProposedChange {
                        setting_id,
                        target_value: SettingValue::String(command),
                        delete_on_apply: false,
                    })
                    .collect();
                self.engine.create_plan(
                    &self.catalog,
                    self.provider.as_ref(),
                    format!("从操作历史恢复「{}」", entry.title_zh),
                    proposals,
                    false,
                )
            }
            HistoryRestore::Unavailable(reason) => Err(DomainError::ValidationFailed(reason)),
        }
    }

    pub fn get_system_overview(&self) -> Result<SystemOverview, DomainError> {
        let snaps = self.snapshots.list_summaries().unwrap_or_default();
        let last_at = snaps.first().map(|s| s.created_at);
        Ok(self.provider.system_overview(snaps.len(), last_at))
    }

    pub fn get_advanced_snapshot(&self) -> AdvancedSnapshot {
        self.provider.advanced_snapshot()
    }

    pub fn open_settings_uri(&self, uri: &str) -> Result<String, DomainError> {
        self.provider.open_ms_settings_uri(uri)
    }
}


fn derive_snapshot_command_restore(
    setting_id: &str,
    snapshot: &SettingValue,
    current: &SettingValue,
) -> Option<String> {
    let snap = match snapshot {
        SettingValue::String(s) => s.as_str(),
        _ => return None,
    };
    let cur = match current {
        SettingValue::String(s) => s.as_str(),
        _ => "",
    };
    if snap == cur {
        return None;
    }
    match setting_id {
        "devices.bluetooth_uri" => {
            let want = field_from_summary(snap, "power")?;
            let now = field_from_summary(cur, "power").unwrap_or("");
            if want == now {
                return None;
            }
            match want {
                "on" => Some("power:on".into()),
                "off" => Some("power:off".into()),
                _ => None,
            }
        }
        "system.sound_endpoints" => {
            // Snapshot "out=Speakers*||..." → restore default_out:Speakers
            let want_out = starred_name(snap, "out")?;
            let now_out = starred_name(cur, "out");
            if Some(want_out.as_str()) != now_out.as_deref() {
                return Some(format!("default_out:{want_out}"));
            }
            let want_in = starred_name(snap, "in")?;
            let now_in = starred_name(cur, "in");
            if Some(want_in.as_str()) != now_in.as_deref() {
                return Some(format!("default_in:{want_in}"));
            }
            None
        }
        "devices.printers_uri" => {
            // "printers (N): Name*||Other" style if present; else None
            let want = starred_printer(snap)?;
            let now = starred_printer(cur);
            if Some(want.as_str()) == now.as_deref() {
                return None;
            }
            Some(format!("default:{want}"))
        }
        "update.pause_restore" => None,
        _ => None,
    }
}

fn starred_name(blob: &str, key: &str) -> Option<String> {
    let field = field_from_summary(blob, key)?;
    for part in field.split("||") {
        let part = part.trim();
        if let Some(name) = part.strip_suffix('*') {
            let name = name.trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    None
}

fn starred_printer(blob: &str) -> Option<String> {
    let start = blob.find(':')?;
    let list = blob[start + 1..].trim();
    for part in list.split("||") {
        let part = part.trim();
        if let Some(name) = part.strip_suffix('*') {
            let name = name.trim();
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    None
}

fn field_from_summary<'a>(blob: &'a str, key: &str) -> Option<&'a str> {
    for part in blob.split(|c| c == ';' || c == ',') {
        let part = part.trim();
        if let Some(rest) = part.strip_prefix(&format!("{key}=")) {
            return Some(rest.trim());
        }
        // also allow "bluetooth: power=on ..."
        if let Some(idx) = part.find(&format!("{key}=")) {
            let rest = &part[idx + key.len() + 1..];
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            return Some(rest[..end].trim());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_to_end_app_core_flow_snapshot_diff_and_restore() {
        let dir = std::env::temp_dir().join(format!("ns-core-test-{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)));
        let core = AppCore::new(&dir).unwrap();

        let state = core.get_app_state().unwrap();
        assert_eq!(state.snapshot_count, 1); // auto baseline snapshot

        // Create one-click integration plan & execute (4 items, including Win+I takeover)
        let plan = core.create_one_click_integration_plan(true).unwrap();
        assert_eq!(plan.changes.len(), 4);
        let res = core.confirm_and_execute_plan(&plan.plan_id, true, None).unwrap();
        assert!(res.success);
        let integ_after = core.get_app_state().unwrap().integration_status;
        assert!(integ_after.win_i_hotkey_enabled);
        assert!(integ_after.protocol_registered);
        assert!(integ_after.auto_start_tray);
        assert!(integ_after.start_menu_pinned);

        // Win+I takeover can be turned off again (sandbox simulates the switch)
        let off_plan = core
            .create_operation_plan("integration.win_i_hotkey", SettingValue::Bool(false), false)
            .unwrap();
        assert!(core.confirm_and_execute_plan(&off_plan.plan_id, true, None).unwrap().success);
        assert!(!core.get_app_state().unwrap().integration_status.win_i_hotkey_enabled);
        let on_plan = core
            .create_operation_plan("integration.win_i_hotkey", SettingValue::Bool(true), false)
            .unwrap();
        assert!(core.confirm_and_execute_plan(&on_plan.plan_id, true, None).unwrap().success);
        assert!(core.get_app_state().unwrap().integration_status.win_i_hotkey_enabled);

        let history = core.list_operation_history(50).unwrap();
        assert!(
            history.len() >= 3,
            "each applied change should be recorded in operation history"
        );
        assert_eq!(history[0].setting_id.is_empty(), false);

        // Diff against baseline snapshot should show 4 changes
        let snaps = core.list_snapshots().unwrap();
        let baseline = snaps.last().unwrap();
        let diff = core.diff_snapshot(&baseline.id).unwrap();
        assert_eq!(diff.changed_entries.len(), 4);

        // Restore from baseline
        let restore_plan = core.plan_snapshot_restore(&baseline.id, None).unwrap();
        let restore_res = core.confirm_and_execute_plan(&restore_plan.plan_id, true, None).unwrap();
        assert!(restore_res.success);
        assert!(!core.get_app_state().unwrap().integration_status.protocol_registered);

        // Dedicated history restore for a single setting (pause updates style)
        let pause_plan = core
            .create_operation_plan(
                "update.pause_updates",
                SettingValue::String("indefinite".into()),
                false,
            )
            .unwrap();
        let pause_res = core
            .confirm_and_execute_plan(&pause_plan.plan_id, true, None)
            .unwrap();
        assert!(pause_res.success);
        let hist = core.list_operation_history(20).unwrap();
        let pause_entry = hist
            .iter()
            .find(|e| e.setting_id == "update.pause_updates")
            .expect("pause update history");
        let hist_restore = core.plan_restore_from_history(&pause_entry.id).unwrap();
        assert_eq!(hist_restore.changes.len(), 1);
        assert_eq!(
            hist_restore.changes[0].target_value,
            SettingValue::String("off".into())
        );
        let hist_restore_res = core
            .confirm_and_execute_plan(&hist_restore.plan_id, true, None)
            .unwrap();
        assert!(hist_restore_res.success);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn history_restore_reverses_device_disable_and_rejects_dns_flush() {
        let dir = std::env::temp_dir().join(format!("rudderset-hist-{}", uuid_like()));
        let core = AppCore::new(&dir).unwrap();

        let refresh = core
            .create_operation_plan(
                "devices.device_manager",
                SettingValue::String("refresh".into()),
                false,
            )
            .unwrap();
        assert!(core.confirm_and_execute_plan(&refresh.plan_id, true, None).unwrap().success);

        let disable = core
            .create_operation_plan(
                "devices.device_manager",
                SettingValue::String("disable:SANDBOX/DEV/1".into()),
                false,
            )
            .unwrap();
        assert!(core.confirm_and_execute_plan(&disable.plan_id, true, None).unwrap().success);
        let disabled = core.provider.read_setting("devices.device_manager").unwrap();
        assert!(matches!(disabled, SettingValue::String(ref s) if s.contains("off|Sandbox Audio|SANDBOX/DEV/1")));

        let hist = core.list_operation_history(20).unwrap();
        let disable_entry = hist
            .iter()
            .find(|e| e.setting_id == "devices.device_manager" && e.new_value == SettingValue::String("disable:SANDBOX/DEV/1".into()))
            .expect("disable history");
        assert!(disable_entry.restore_available, "{:?}", disable_entry.restore_unavailable_reason_zh);
        let plan = core.plan_restore_from_history(&disable_entry.id).unwrap();
        assert_eq!(plan.changes[0].target_value, SettingValue::String("enable:SANDBOX/DEV/1".into()));
        let restored = core.confirm_and_execute_plan(&plan.plan_id, true, None).unwrap();
        assert!(restored.success, "{:?}", restored.error_message);
        let after = core.provider.read_setting("devices.device_manager").unwrap();
        assert!(matches!(after, SettingValue::String(ref s) if s.contains("on|Sandbox Audio|SANDBOX/DEV/1")));

        let flush = core
            .create_operation_plan(
                "advanced.flush_dns_cache",
                SettingValue::String("flush".into()),
                false,
            )
            .unwrap();
        assert!(core.confirm_and_execute_plan(&flush.plan_id, true, None).unwrap().success);
        let hist = core.list_operation_history(20).unwrap();
        let flush_entry = hist
            .iter()
            .find(|e| e.setting_id == "advanced.flush_dns_cache")
            .expect("flush history");
        assert!(!flush_entry.restore_available);
        let err = core.plan_restore_from_history(&flush_entry.id).unwrap_err().to_string();
        assert!(err.contains("无法恢复") || err.contains("DNS"), "{err}");

        let bad = core.create_operation_plan(
            "advanced.cleanmgr",
            SettingValue::String("ready".into()),
            false,
        );
        if let Ok(bad) = bad {
            let res = core.confirm_and_execute_plan(&bad.plan_id, true, None).unwrap();
            assert!(!res.success, "status summary must not count as disk cleanup");
        }

        let _ = fs::remove_dir_all(&dir);
    }

    fn uuid_like() -> u128 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    }

    #[test]
    fn history_restore_deletes_originally_absent_policy_registry_value() {
        let dir = std::env::temp_dir().join(format!("rudderset-policy-del-{}", uuid_like()));
        let core = AppCore::new(&dir).unwrap();

        // Originally absent policy key
        assert!(!core.provider.value_exists("privacy.activity_history").unwrap());

        let plan = core
            .create_operation_plan("privacy.activity_history", SettingValue::Bool(true), false)
            .unwrap();
        assert!(plan.changes[0].previous_value_absent);
        let res = core.confirm_and_execute_plan(&plan.plan_id, true, None).unwrap();
        assert!(res.success);
        assert!(core.provider.value_exists("privacy.activity_history").unwrap());

        let hist = core.list_operation_history(20).unwrap();
        let entry = hist
            .iter()
            .find(|e| e.setting_id == "privacy.activity_history")
            .expect("activity history entry");
        assert!(entry.previous_value_absent);

        // Restoring from history must plan a delete_on_apply and remove the value
        let restore_plan = core.plan_restore_from_history(&entry.id).unwrap();
        assert!(restore_plan.changes[0].delete_on_apply);
        let restore_res = core
            .confirm_and_execute_plan(&restore_plan.plan_id, true, None)
            .unwrap();
        assert!(restore_res.success);
        assert!(restore_res.applied_changes[0].deleted);
        assert!(
            !core.provider.value_exists("privacy.activity_history").unwrap(),
            "restoring an originally absent Policy value must delete it rather than writing a default"
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
