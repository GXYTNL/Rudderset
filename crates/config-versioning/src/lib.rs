use chrono::Utc;
use new_settings_catalog::SettingsCatalog;
use new_settings_config_schema::{check_schema_compatibility, CURRENT_SCHEMA_VERSION};
use new_settings_domain::{
    DomainError, ProviderMode, RiskLevel, SettingValue, Snapshot, SnapshotDiff, SnapshotDiffEntry,
    SnapshotSummary, SnapshotTrigger,
};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub struct SnapshotManager {
    dir: PathBuf,
}

impl SnapshotManager {
    pub fn new<P: AsRef<Path>>(dir: P) -> Result<Self, DomainError> {
        let dir = dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)
            .map_err(|e| DomainError::StorageError(format!("failed to create snapshot dir: {}", e)))?;
        Ok(Self { dir })
    }

    pub fn compute_checksum(values: &BTreeMap<String, SettingValue>, schema_version: u32) -> String {
        let canonical = serde_json::to_string(&(schema_version, values)).unwrap_or_default();
        let mut hasher = Sha256::new();
        hasher.update(canonical.as_bytes());
        let digest = hasher.finalize();
        digest.iter().map(|b| format!("{:02x}", b)).collect()
    }

    pub fn verify_integrity(snapshot: &Snapshot) -> bool {
        let expected = Self::compute_checksum(&snapshot.values, snapshot.schema_version);
        expected == snapshot.checksum_sha256
    }

    pub fn create_snapshot(
        &self,
        name: String,
        description: String,
        trigger: SnapshotTrigger,
        provider_mode: ProviderMode,
        values: BTreeMap<String, SettingValue>,
        non_recoverable_ids: Vec<String>,
    ) -> Result<Snapshot, DomainError> {
        let id = format!("snap-{}", &Uuid::new_v4().to_string()[..12]);
        let checksum_sha256 = Self::compute_checksum(&values, CURRENT_SCHEMA_VERSION);
        let snapshot = Snapshot {
            id: id.clone(),
            name,
            description,
            trigger,
            created_at: Utc::now(),
            provider_mode,
            schema_version: CURRENT_SCHEMA_VERSION,
            checksum_sha256,
            values,
            non_recoverable_ids,
        };

        let path = self.snapshot_path(&id);
        let json = serde_json::to_string_pretty(&snapshot)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        fs::write(&path, json).map_err(|e| DomainError::StorageError(e.to_string()))?;
        Ok(snapshot)
    }

    pub fn get_snapshot(&self, id: &str) -> Result<Snapshot, DomainError> {
        let path = self.snapshot_path(id);
        if !path.exists() {
            return Err(DomainError::SnapshotNotFound(id.to_string()));
        }
        let content = fs::read_to_string(&path)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        let snap: Snapshot = serde_json::from_str(&content)
            .map_err(|e| DomainError::StorageError(format!("corrupt snapshot {}: {}", id, e)))?;
        check_schema_compatibility(snap.schema_version)?;
        Ok(snap)
    }

    pub fn list_summaries(&self) -> Result<Vec<SnapshotSummary>, DomainError> {
        let mut summaries = Vec::new();
        let entries = fs::read_dir(&self.dir)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(snap) = serde_json::from_str::<Snapshot>(&content) {
                    let integrity_valid = Self::verify_integrity(&snap);
                    summaries.push(SnapshotSummary {
                        id: snap.id,
                        name: snap.name,
                        description: snap.description,
                        trigger: snap.trigger,
                        created_at: snap.created_at,
                        provider_mode: snap.provider_mode,
                        item_count: snap.values.len(),
                        checksum_sha256: snap.checksum_sha256,
                        integrity_valid,
                    });
                }
            }
        }
        summaries.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(summaries)
    }

    pub fn diff_against_current(
        &self,
        snapshot_id: &str,
        current_values: &BTreeMap<String, SettingValue>,
        catalog: &SettingsCatalog,
    ) -> Result<SnapshotDiff, DomainError> {
        let snap = self.get_snapshot(snapshot_id)?;
        let integrity_valid = Self::verify_integrity(&snap);
        if !integrity_valid {
            return Err(DomainError::IntegrityError(format!(
                "快照 {} SHA-256 校验失败，内容可能已被篡改或损坏",
                snapshot_id
            )));
        }

        let mut changed_entries = Vec::new();
        let mut unchanged_count = 0usize;

        for (id, snap_val) in &snap.values {
            let cur_val = current_values
                .get(id)
                .cloned()
                .unwrap_or(SettingValue::None);
            if &cur_val != snap_val {
                let meta = catalog.get(id);
                changed_entries.push(SnapshotDiffEntry {
                    setting_id: id.clone(),
                    title_zh: meta
                        .map(|m| m.title_zh.clone())
                        .unwrap_or_else(|| id.clone()),
                    category: meta.map(|m| m.category),
                    snapshot_value: snap_val.clone(),
                    current_value: cur_val,
                    recoverable: meta.map(|m| m.recoverable).unwrap_or(false),
                    risk_level: meta.map(|m| m.risk_level).unwrap_or(RiskLevel::Medium),
                });
            } else {
                unchanged_count += 1;
            }
        }

        Ok(SnapshotDiff {
            snapshot_id: snap.id,
            snapshot_name: snap.name,
            compared_at: Utc::now(),
            total_compared: snap.values.len(),
            changed_entries,
            unchanged_count,
            integrity_valid,
        })
    }

    fn snapshot_path(&self, id: &str) -> PathBuf {
        let safe_id: String = id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        self.dir.join(format!("{}.json", safe_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_checksum_diff_and_tamper_detection() {
        let temp_dir = std::env::temp_dir().join(format!("ns-snap-test-{}", Uuid::new_v4()));
        let mgr = SnapshotManager::new(&temp_dir).unwrap();
        let catalog = SettingsCatalog::new();

        let mut initial = BTreeMap::new();
        initial.insert("personalization.app_theme".into(), SettingValue::Bool(true));
        initial.insert("personalization.taskbar_alignment".into(), SettingValue::String("center".into()));

        let snap = mgr
            .create_snapshot(
                "测试基线".into(),
                "单元测试快照".into(),
                SnapshotTrigger::Manual,
                ProviderMode::SandboxSimulation,
                initial.clone(),
                vec![],
            )
            .unwrap();
        assert!(SnapshotManager::verify_integrity(&snap));

        let mut modified = initial.clone();
        modified.insert("personalization.app_theme".into(), SettingValue::Bool(false));

        let diff = mgr.diff_against_current(&snap.id, &modified, &catalog).unwrap();
        assert_eq!(diff.changed_entries.len(), 1);
        assert_eq!(diff.unchanged_count, 1);
        assert_eq!(diff.changed_entries[0].setting_id, "personalization.app_theme");

        // Tamper with snapshot file on disk and verify SHA-256 catches it
        let path = temp_dir.join(format!("{}.json", snap.id));
        let tampered = fs::read_to_string(&path).unwrap().replace("center", "left");
        fs::write(&path, tampered).unwrap();
        assert!(mgr.diff_against_current(&snap.id, &modified, &catalog).is_err());

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
