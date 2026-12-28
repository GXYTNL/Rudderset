use chrono::Utc;
use new_settings_audit_log::{AuditLogStore, OperationHistoryStore};
use new_settings_catalog::SettingsCatalog;
use new_settings_config_schema::validate_setting_value;
use new_settings_config_versioning::SnapshotManager;
use new_settings_domain::{OperationHistoryEntry, 
    AppliedChange, AuditEntry, DomainError, OperationPlan, OperationResult, PermissionScope,
    PlannedChange, RiskLevel, SettingValue, SnapshotTrigger, WorkflowStage,
};
use new_settings_windows_integration::SystemProvider;
use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;

pub const CRITICAL_CONFIRM_PHRASE: &str = "CONFIRM CRITICAL";

#[derive(Debug, Clone)]
pub struct ProposedChange {
    pub setting_id: String,
    pub target_value: SettingValue,
    pub delete_on_apply: bool,
}

/// Enforces DISCOVER -> VALIDATE -> SNAPSHOT -> PREVIEW -> USER_CONFIRM -> EXECUTE -> VERIFY -> COMMIT
/// and ROLLBACK -> VERIFY_ROLLBACK -> REPORT_ERROR on any failure.
pub struct OperationEngine {
    pending_plans: Mutex<HashMap<String, OperationPlan>>,
}

impl Default for OperationEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl OperationEngine {
    pub fn new() -> Self {
        Self {
            pending_plans: Mutex::new(HashMap::new()),
        }
    }

    pub fn create_plan(
        &self,
        catalog: &SettingsCatalog,
        provider: &dyn SystemProvider,
        summary_zh: String,
        proposals: Vec<ProposedChange>,
        simulate_failure: bool,
    ) -> Result<OperationPlan, DomainError> {
        if proposals.is_empty() {
            return Err(DomainError::ValidationFailed("操作计划不能为空".into()));
        }

        let mut changes = Vec::new();
        let mut highest_risk = RiskLevel::Low;
        let mut requires_admin = false;
        let mut warnings = Vec::new();

        // DISCOVER + VALIDATE
        for prop in proposals {
            let item = catalog
                .get(&prop.setting_id)
                .ok_or_else(|| DomainError::SettingNotFound(prop.setting_id.clone()))?;

            validate_setting_value(item, &prop.target_value)?;

            let previous_value = provider.read_setting(&item.id)?;
            let previous_value_absent = !provider.value_exists(&item.id).unwrap_or(true);
            if item.risk_level > highest_risk {
                highest_risk = item.risk_level;
            }
            if matches!(
                item.permission_scope,
                PermissionScope::Admin | PermissionScope::System
            ) {
                requires_admin = true;
            }
            if !item.recoverable {
                warnings.push(format!(
                    "「{}」不支持自动状态回滚，请谨慎确认。",
                    item.title_zh
                ));
            }
            if let Some(note) = &item.notes_zh {
                warnings.push(note.clone());
            }

            if prop.delete_on_apply {
                warnings.push(format!(
                    "恢复「{}」时将直接删除原不存在的注册表/策略值，使系统回归未配置默认状态。",
                    item.title_zh
                ));
            }
            changes.push(PlannedChange {
                setting_id: item.id.clone(),
                title_zh: item.title_zh.clone(),
                previous_value,
                previous_value_absent,
                target_value: prop.target_value,
                delete_on_apply: prop.delete_on_apply,
                risk_level: item.risk_level,
                permission_scope: item.permission_scope,
                recoverable: item.recoverable,
                registry_or_api_hint: item.registry_or_api_hint.clone(),
            });
        }

        let requires_snapshot = highest_risk >= RiskLevel::Medium || changes.len() > 1;
        let requires_double_confirm = highest_risk == RiskLevel::Critical;
        if requires_double_confirm {
            warnings.push(format!(
                "CRITICAL 级系统安全操作：必须输入二次确认短语 「{}」 才能执行（高级模式也不可跳过）。",
                CRITICAL_CONFIRM_PHRASE
            ));
        }
        if requires_admin {
            warnings.push("包含需要管理员权限（UAC）的系统级设置项。".to_string());
        }

        let plan_id = format!("plan-{}", &Uuid::new_v4().to_string()[..12]);
        let plan = OperationPlan {
            plan_id: plan_id.clone(),
            created_at: Utc::now(),
            stage: WorkflowStage::Preview,
            summary_zh,
            changes,
            highest_risk,
            requires_admin,
            requires_snapshot,
            requires_double_confirm,
            double_confirm_phrase: if requires_double_confirm {
                Some(CRITICAL_CONFIRM_PHRASE.to_string())
            } else {
                None
            },
            pre_snapshot_id: None,
            warnings,
            provider_mode: provider.mode(),
            simulate_failure,
        };

        let mut guard = self
            .pending_plans
            .lock()
            .map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
        guard.insert(plan_id, plan.clone());
        Ok(plan)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn confirm_and_execute(
        &self,
        plan_id: &str,
        user_confirmed: bool,
        double_confirm_input: Option<&str>,
        catalog: &SettingsCatalog,
        provider: &dyn SystemProvider,
        snapshots: &SnapshotManager,
        audit: &AuditLogStore,
        history: &OperationHistoryStore,
    ) -> Result<OperationResult, DomainError> {
        if !user_confirmed {
            return Err(DomainError::ConfirmationRequired(
                "必须由用户明确确认后才能执行任何系统修改".into(),
            ));
        }

        let plan = {
            let mut guard = self
                .pending_plans
                .lock()
                .map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
            let existing = guard
                .get(plan_id)
                .cloned()
                .ok_or_else(|| DomainError::PlanNotFound(plan_id.to_string()))?;

            // Enforce CRITICAL double confirmation BEFORE removing plan
            if existing.requires_double_confirm {
                let provided = double_confirm_input.unwrap_or("").trim();
                if provided != CRITICAL_CONFIRM_PHRASE {
                    return Err(DomainError::ConfirmationRequired(format!(
                        "CRITICAL 级操作需要输入精确二次确认短语 「{}」，拒绝静默执行",
                        CRITICAL_CONFIRM_PHRASE
                    )));
                }
            }
            guard.remove(plan_id).unwrap()
        };

        // SNAPSHOT stage (mandatory for Medium/High/Critical or batch operations)
        let pre_snapshot_id = if plan.requires_snapshot {
            let values = provider.read_all_recoverable(catalog)?;
            let non_rec: Vec<String> = catalog
                .all()
                .iter()
                .filter(|i| !i.recoverable)
                .map(|i| i.id.clone())
                .collect();
            let snap = snapshots.create_snapshot(
                format!("操作前自动快照：{}", plan.summary_zh),
                format!("计划 {} 执行前自动保护备份", plan.plan_id),
                SnapshotTrigger::PreOperation,
                provider.mode(),
                values,
                non_rec,
            )?;
            Some(snap.id)
        } else {
            None
        };

        // EXECUTE + VERIFY
        let mut applied = Vec::new();
        let mut failure_reason: Option<String> = None;

        for change in &plan.changes {
            if change.delete_on_apply {
                if let Err(err) = provider.delete_setting_value(&change.setting_id) {
                    failure_reason = Some(format!("删除 {} 策略/注册表值失败: {}", change.setting_id, err));
                    break;
                }
            } else if let Err(err) = provider.write_setting(&change.setting_id, &change.target_value) {
                failure_reason = Some(format!("写入 {} 失败: {}", change.setting_id, err));
                break;
            }

            if plan.simulate_failure {
                failure_reason = Some(format!(
                    "验证阶段触发模拟故障（{}），自动启动安全回滚",
                    change.setting_id
                ));
                applied.push(AppliedChange {
                    setting_id: change.setting_id.clone(),
                    previous_value: change.previous_value.clone(),
                    previous_value_absent: change.previous_value_absent,
                    target_value: change.target_value.clone(),
                    deleted: change.delete_on_apply,
                    verified_value: SettingValue::None,
                    matched: false,
                });
                break;
            }

            let verified = provider
                .read_setting(&change.setting_id)
                .unwrap_or(SettingValue::None);
            // Command settings read back a status summary, not the command that
            // was sent. The provider already returns an error when the command
            // fails, so a successful write is the verification for those.
            let matched = if change.delete_on_apply {
                !provider.value_exists(&change.setting_id).unwrap_or(true)
            } else {
                verified == change.target_value
                    || (new_settings_windows_integration::is_command_setting(&change.setting_id)
                        && matches!(change.target_value, SettingValue::String(_)))
            };
            applied.push(AppliedChange {
                setting_id: change.setting_id.clone(),
                previous_value: change.previous_value.clone(),
                previous_value_absent: change.previous_value_absent,
                target_value: change.target_value.clone(),
                deleted: change.delete_on_apply,
                verified_value: verified,
                matched,
            });
            if !matched {
                failure_reason = Some(format!(
                    "写入后回读校验失败：{} 预期 {}，实际不一致",
                    change.setting_id,
                    change.target_value.display_human()
                ));
                break;
            }
        }

        // ROLLBACK + VERIFY_ROLLBACK on failure
        let mut rolled_back = false;
        let mut rollback_verified = false;

        let (final_stage, success) = if failure_reason.is_some() {
            rolled_back = true;
            let mut all_restored = true;
            for item in applied.iter().rev() {
                if !rollback_applied_change(provider, item) {
                    all_restored = false;
                }
            }
            rollback_verified = all_restored;
            (
                if rollback_verified {
                    WorkflowStage::VerifyRollback
                } else {
                    WorkflowStage::ReportError
                },
                false,
            )
        } else {
            (WorkflowStage::Commit, true)
        };

        let audit_entry_id = format!("aud-{}", &Uuid::new_v4().to_string()[..12]);
        let audit_entry = AuditEntry {
            id: audit_entry_id.clone(),
            timestamp: Utc::now(),
            action: if success {
                "EXECUTE_AND_COMMIT".into()
            } else {
                "EXECUTE_FAILED_ROLLBACK".into()
            },
            plan_id: Some(plan.plan_id.clone()),
            setting_ids: plan.changes.iter().map(|c| c.setting_id.clone()).collect(),
            risk_level: plan.highest_risk,
            user_confirmed,
            double_confirmed: plan.requires_double_confirm,
            snapshot_id: pre_snapshot_id.clone(),
            success,
            rolled_back,
            provider_mode: provider.mode(),
            details: failure_reason
                .clone()
                .unwrap_or_else(|| format!("成功应用并验证 {} 项设置：{}", applied.len(), plan.summary_zh)),
        };
        let _ = audit.append(&audit_entry);

        // Dedicated per-setting operation history (before/after) for mistaken-op restore.
        if success {
            for change in &applied {
                let title = catalog
                    .get(&change.setting_id)
                    .map(|i| i.title_zh.clone())
                    .unwrap_or_else(|| change.setting_id.clone());
                let hist = OperationHistoryEntry {
                    id: Uuid::new_v4().to_string(),
                    timestamp: Utc::now(),
                    plan_id: plan.plan_id.clone(),
                    setting_id: change.setting_id.clone(),
                    title_zh: title,
                    previous_value: change.previous_value.clone(),
                    previous_value_absent: change.previous_value_absent,
                    new_value: change.target_value.clone(),
                    verified_value: change.verified_value.clone(),
                    risk_level: plan.highest_risk,
                    success: true,
                    rolled_back: false,
                    restored_from_history: false,
                    restore_available: true,
                    restore_unavailable_reason_zh: None,
                    snapshot_id: pre_snapshot_id.clone(),
                    provider_mode: provider.mode(),
                    details_zh: format!(
                        "已从 {} 变更为 {}",
                        change.previous_value.display_human(),
                        change.target_value.display_human()
                    ),
                };
                let _ = history.append(&hist);
            }
        }

        Ok(OperationResult {
            plan_id: plan.plan_id,
            executed_at: Utc::now(),
            success,
            final_stage,
            pre_snapshot_id,
            applied_changes: applied,
            rolled_back,
            rollback_verified,
            error_message: failure_reason,
            audit_entry_id,
        })
    }
}


/// Roll back one applied change. Command settings must not be "restored" by
/// writing the earlier status summary back.
fn rollback_applied_change(provider: &dyn SystemProvider, item: &AppliedChange) -> bool {
    use new_settings_windows_integration::history_restore::{
        plan_history_restore_with_absent, HistoryRestore,
    };
    let plan = if item.deleted {
        // Rolling back a delete means restoring the previously existing value (if any).
        if item.previous_value_absent {
            HistoryRestore::DeleteValue
        } else {
            HistoryRestore::PreviousValue
        }
    } else {
        plan_history_restore_with_absent(
            &item.setting_id,
            &item.previous_value,
            item.previous_value_absent,
            &item.target_value,
        )
    };
    match plan {
        HistoryRestore::DeleteValue => {
            if provider.delete_setting_value(&item.setting_id).is_err() {
                return false;
            }
            !provider.value_exists(&item.setting_id).unwrap_or(true)
        }
        HistoryRestore::PreviousValue => {
            if provider
                .write_setting(&item.setting_id, &item.previous_value)
                .is_err()
            {
                return false;
            }
            let recheck = provider
                .read_setting(&item.setting_id)
                .unwrap_or(SettingValue::None);
            recheck == item.previous_value
        }
        HistoryRestore::Commands(commands) => {
            for (setting_id, command) in commands {
                if provider
                    .write_setting(&setting_id, &SettingValue::String(command))
                    .is_err()
                {
                    return false;
                }
            }
            true
        }
        HistoryRestore::Unavailable(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use new_settings_windows_integration::sandbox::SandboxProvider;

    #[test]
    fn enforces_critical_double_confirm_and_auto_rollback() {
        let dir = std::env::temp_dir().join(format!("ns-op-test-{}", Uuid::new_v4()));
        let catalog = SettingsCatalog::new();
        let provider = SandboxProvider::new(&dir, &catalog).unwrap();
        let snapshots = SnapshotManager::new(dir.join("snapshots")).unwrap();
        let audit = AuditLogStore::new(dir.join("audit")).unwrap();
        let history = OperationHistoryStore::new(dir.join("history")).unwrap();
        let engine = OperationEngine::new();

        // 1. CRITICAL setting must reject without double confirm phrase
        let crit_plan = engine
            .create_plan(
                &catalog,
                &provider,
                "修改 UAC".into(),
                vec![ProposedChange {
                    setting_id: "advanced.uac_prompt_policy".into(),
                    delete_on_apply: false, target_value: SettingValue::String("always_notify".into()),
                }],
                false,
            )
            .unwrap();
        assert!(crit_plan.requires_double_confirm);
        assert!(engine
            .confirm_and_execute(&crit_plan.plan_id, true, Some("wrong"), &catalog, &provider, &snapshots, &audit, &history)
            .is_err());

        // Succeeds with exact phrase
        let ok_res = engine
            .confirm_and_execute(
                &crit_plan.plan_id,
                true,
                Some(CRITICAL_CONFIRM_PHRASE),
                &catalog,
                &provider,
                &snapshots, &audit, &history)
            .unwrap();
        assert!(ok_res.success);
        assert!(ok_res.pre_snapshot_id.is_some());
        assert_eq!(
            provider.read_setting("advanced.uac_prompt_policy").unwrap(),
            SettingValue::String("always_notify".into())
        );

        // 2. Simulated failure must trigger automatic ROLLBACK + VERIFY_ROLLBACK
        let before = provider.read_setting("personalization.app_theme").unwrap();
        let fail_plan = engine
            .create_plan(
                &catalog,
                &provider,
                "测试自动回滚".into(),
                vec![ProposedChange {
                    setting_id: "personalization.app_theme".into(),
                    delete_on_apply: false, target_value: SettingValue::Bool(false),
                }],
                true,
            )
            .unwrap();
        let fail_res = engine
            .confirm_and_execute(&fail_plan.plan_id, true, None, &catalog, &provider, &snapshots, &audit, &history)
            .unwrap();
        assert!(!fail_res.success);
        assert!(fail_res.rolled_back);
        assert!(fail_res.rollback_verified);
        assert_eq!(fail_res.final_stage, WorkflowStage::VerifyRollback);
        assert_eq!(provider.read_setting("personalization.app_theme").unwrap(), before);

        // Audit log recorded both operations
        let logs = audit.list_recent(10).unwrap();
        assert_eq!(logs.len(), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn restore_point_create_command_commits_even_though_readback_is_a_summary() {
        let dir = std::env::temp_dir().join(format!("ns-op-restore-{}", Uuid::new_v4()));
        let catalog = SettingsCatalog::new();
        let provider = SandboxProvider::new(&dir, &catalog).unwrap();
        let snapshots = SnapshotManager::new(dir.join("snapshots")).unwrap();
        let audit = AuditLogStore::new(dir.join("audit")).unwrap();
        let history = OperationHistoryStore::new(dir.join("history")).unwrap();
        let engine = OperationEngine::new();

        let plan = engine
            .create_plan(
                &catalog,
                &provider,
                "创建还原点".into(),
                vec![ProposedChange {
                    setting_id: "system.system_restore".into(),
                    delete_on_apply: false, target_value: SettingValue::String("create".into()),
                }],
                false,
            )
            .unwrap();
        let res = engine
            .confirm_and_execute(&plan.plan_id, true, None, &catalog, &provider, &snapshots, &audit, &history)
            .unwrap();
        assert!(res.success, "{:?}", res.error_message);
        assert!(!res.rolled_back);

        let bad = engine.create_plan(
            &catalog,
            &provider,
            "占位命令".into(),
            vec![ProposedChange {
                setting_id: "system.system_restore".into(),
                delete_on_apply: false, target_value: SettingValue::String("executed_1".into()),
            }],
            false,
        );
        if let Ok(bad) = bad {
            let res = engine
                .confirm_and_execute(&bad.plan_id, true, None, &catalog, &provider, &snapshots, &audit, &history)
                .unwrap();
            assert!(!res.success);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rollback_deletes_originally_absent_policy_value() {
        let dir = std::env::temp_dir().join(format!("op-eng-policy-rb-{}", Uuid::new_v4()));
        let catalog = SettingsCatalog::new();
        let provider = new_settings_windows_integration::sandbox::SandboxProvider::new(&dir, &catalog).unwrap();
        let snapshots = SnapshotManager::new(&dir).unwrap();
        let audit = AuditLogStore::new(&dir).unwrap();
        let history = OperationHistoryStore::new(&dir).unwrap();
        let engine = OperationEngine::new();

        // Policy key is absent initially
        assert!(!provider.value_exists("privacy.diagnostic_level").unwrap());

        // Simulate failure during write -> rollback must delete the value, leaving value_exists == false
        let plan = engine
            .create_plan(
                &catalog,
                &provider,
                "测试策略值失败回滚删除".into(),
                vec![ProposedChange {
                    setting_id: "privacy.diagnostic_level".into(),
                    target_value: SettingValue::String("optional".into()),
                    delete_on_apply: false,
                }],
                true,
            )
            .unwrap();
        assert!(plan.changes[0].previous_value_absent);

        let res = engine
            .confirm_and_execute(
                &plan.plan_id,
                true,
                None,
                &catalog,
                &provider,
                &snapshots,
                &audit,
                &history,
            )
            .unwrap();
        assert!(!res.success);
        assert!(res.rolled_back);
        assert!(res.rollback_verified);
        assert!(
            !provider.value_exists("privacy.diagnostic_level").unwrap(),
            "rollback of an originally absent Policy key must delete the value instead of writing a default"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
