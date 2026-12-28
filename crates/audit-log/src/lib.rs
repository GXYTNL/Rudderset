use new_settings_domain::{AuditEntry, DomainError, OperationHistoryEntry};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

pub struct AuditLogStore {
    file_path: PathBuf,
}

impl AuditLogStore {
    pub fn new<P: AsRef<Path>>(dir: P) -> Result<Self, DomainError> {
        let dir = dir.as_ref();
        fs::create_dir_all(dir)
            .map_err(|e| DomainError::StorageError(format!("failed to create audit dir: {}", e)))?;
        Ok(Self {
            file_path: dir.join("audit.jsonl"),
        })
    }

    pub fn append(&self, entry: &AuditEntry) -> Result<(), DomainError> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        let line = serde_json::to_string(entry)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        writeln!(file, "{}", line).map_err(|e| DomainError::StorageError(e.to_string()))?;
        Ok(())
    }

    pub fn list_recent(&self, limit: usize) -> Result<Vec<AuditEntry>, DomainError> {
        if !self.file_path.exists() {
            return Ok(Vec::new());
        }
        let file = fs::File::open(&self.file_path)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        let reader = BufReader::new(file);
        let mut entries = Vec::new();
        for line in reader.lines().map_while(Result::ok) {
            if let Ok(entry) = serde_json::from_str::<AuditEntry>(&line) {
                entries.push(entry);
            }
        }
        entries.reverse();
        entries.truncate(limit);
        Ok(entries)
    }

    pub fn count(&self) -> Result<usize, DomainError> {
        Ok(self.list_recent(usize::MAX)?.len())
    }
}

/// Dedicated operation history with before/after values for one-click restore.
pub struct OperationHistoryStore {
    file_path: PathBuf,
}

impl OperationHistoryStore {
    pub fn new<P: AsRef<Path>>(dir: P) -> Result<Self, DomainError> {
        let dir = dir.as_ref();
        fs::create_dir_all(dir).map_err(|e| {
            DomainError::StorageError(format!("failed to create operation history dir: {}", e))
        })?;
        Ok(Self {
            file_path: dir.join("operation-history.jsonl"),
        })
    }

    pub fn append(&self, entry: &OperationHistoryEntry) -> Result<(), DomainError> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        let line = serde_json::to_string(entry)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        writeln!(file, "{}", line).map_err(|e| DomainError::StorageError(e.to_string()))?;
        Ok(())
    }

    pub fn list_recent(&self, limit: usize) -> Result<Vec<OperationHistoryEntry>, DomainError> {
        if !self.file_path.exists() {
            return Ok(Vec::new());
        }
        let file = fs::File::open(&self.file_path)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        let reader = BufReader::new(file);
        let mut entries = Vec::new();
        for line in reader.lines().map_while(Result::ok) {
            if let Ok(entry) = serde_json::from_str::<OperationHistoryEntry>(&line) {
                entries.push(entry);
            }
        }
        entries.reverse();
        entries.truncate(limit);
        Ok(entries)
    }

    pub fn get(&self, id: &str) -> Result<OperationHistoryEntry, DomainError> {
        self.list_recent(usize::MAX)?
            .into_iter()
            .find(|e| e.id == id)
            .ok_or_else(|| DomainError::HistoryNotFound(id.to_string()))
    }

    /// Mark an entry as restored by appending a compensating history record is handled by AppCore.
    /// This helper only loads the entry to restore from.
    pub fn count(&self) -> Result<usize, DomainError> {
        Ok(self.list_recent(usize::MAX)?.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use new_settings_domain::{ProviderMode, RiskLevel, SettingValue};
    use uuid::Uuid;

    #[test]
    fn appends_and_reads_jsonl_entries() {
        let dir = std::env::temp_dir().join(format!("ns-audit-test-{}", Uuid::new_v4()));
        let store = AuditLogStore::new(&dir).unwrap();
        let entry = AuditEntry {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            action: "EXECUTE_PLAN".into(),
            plan_id: Some("plan-1".into()),
            setting_ids: vec!["personalization.app_theme".into()],
            risk_level: RiskLevel::Low,
            user_confirmed: true,
            double_confirmed: false,
            snapshot_id: Some("snap-1".into()),
            success: true,
            rolled_back: false,
            provider_mode: ProviderMode::SandboxSimulation,
            details: "ok".into(),
        };
        store.append(&entry).unwrap();
        let list = store.list_recent(10).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].action, "EXECUTE_PLAN");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn operation_history_stores_before_after_for_restore() {
        let dir = std::env::temp_dir().join(format!("ns-ophist-test-{}", Uuid::new_v4()));
        let store = OperationHistoryStore::new(&dir).unwrap();
        let entry = OperationHistoryEntry {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            plan_id: "plan-1".into(),
            setting_id: "update.pause_updates".into(),
            title_zh: "暂停 Windows 更新".into(),
            previous_value: SettingValue::String("off".into()),
            previous_value_absent: false,
            new_value: SettingValue::String("35d".into()),
            verified_value: SettingValue::String("35d".into()),
            risk_level: RiskLevel::High,
            success: true,
            rolled_back: false,
            restored_from_history: false,
                    restore_available: true,
                    restore_unavailable_reason_zh: None,
            snapshot_id: Some("snap-1".into()),
            provider_mode: ProviderMode::SandboxSimulation,
            details_zh: "暂停更新已应用".into(),
        };
        store.append(&entry).unwrap();
        let loaded = store.get(&entry.id).unwrap();
        assert_eq!(loaded.setting_id, "update.pause_updates");
        assert_eq!(
            loaded.previous_value,
            SettingValue::String("off".into())
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
