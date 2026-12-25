use new_settings_domain::{
    DomainError, ImplementationStatus, SettingControl, SettingItem, SettingValue,
};

pub const CURRENT_SCHEMA_VERSION: u32 = 1;

/// Validates that a proposed SettingValue matches the setting item's control schema & mutability.
pub fn validate_setting_value(item: &SettingItem, value: &SettingValue) -> Result<(), DomainError> {
    match item.status {
        ImplementationStatus::ReadOnly => {
            return Err(DomainError::OperationNotPermitted(
                item.id.clone(),
                "只读检查项不允许写入修改".to_string(),
            ));
        }
        ImplementationStatus::Uri => {
            return Err(DomainError::OperationNotPermitted(
                item.id.clone(),
                "URI 跳转项请直接打开对应的 Windows 原生设置页面".to_string(),
            ));
        }
        ImplementationStatus::Unsupported | ImplementationStatus::Planned => {
            return Err(DomainError::OperationNotPermitted(
                item.id.clone(),
                "当前环境或版本暂不支持修改此项".to_string(),
            ));
        }
        ImplementationStatus::Native
        | ImplementationStatus::AppPreference
        | ImplementationStatus::Managed => {}
    }

    match (&item.control, value) {
        (SettingControl::Toggle, SettingValue::Bool(_)) => Ok(()),
        (SettingControl::Select { options }, SettingValue::String(s)) => {
            if options.iter().any(|o| o.value == *s) {
                Ok(())
            } else {
                Err(DomainError::ValidationFailed(format!(
                    "值 '{}' 不在允许的选项范围内（{}）",
                    s, item.id
                )))
            }
        }
        (SettingControl::Range { min, max, .. }, SettingValue::Int(v)) => {
            if v >= min && v <= max {
                Ok(())
            } else {
                Err(DomainError::ValidationFailed(format!(
                    "数值 {} 超出允许范围 [{}..={}]（{}）",
                    v, min, max, item.id
                )))
            }
        }
        (SettingControl::Text { .. }, SettingValue::String(s)) => {
            if s.len() > 256 {
                Err(DomainError::ValidationFailed("文本长度不得超过 256 字符".to_string()))
            } else {
                Ok(())
            }
        }
        (SettingControl::Action { .. }, SettingValue::String(_)) => Ok(()),
        _ => Err(DomainError::ValidationFailed(format!(
            "值类型与设置项 '{}' 的控件定义不匹配",
            item.id
        ))),
    }
}

pub fn check_schema_compatibility(version: u32) -> Result<(), DomainError> {
    if version == 0 || version > CURRENT_SCHEMA_VERSION {
        Err(DomainError::ValidationFailed(format!(
            "不兼容的快照 Schema 版本: {} (当前支持 <= {})",
            version, CURRENT_SCHEMA_VERSION
        )))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use new_settings_domain::{PermissionScope, RiskLevel, SettingCategory};

    #[test]
    fn validates_range_and_readonly() {
        let mut item = SettingItem {
            id: "test.range".into(),
            title_zh: "测试滑块".into(),
            title_en: "Test Range".into(),
            description_zh: "".into(),
            category: SettingCategory::System,
            subcategory_zh: "".into(),
            subcategory_en: "".into(),
            pinyin: "ceshi".into(),
            pinyin_initials: "cs".into(),
            aliases: vec![],
            tags: vec![],
            ms_settings_uri: None,
            status: ImplementationStatus::Native,
            risk_level: RiskLevel::Low,
            permission_scope: PermissionScope::User,
            recoverable: true,
            advanced_only: false,
            control: SettingControl::Range { min: 1, max: 20, step: 1, unit: "档".into() },
            default_value: SettingValue::Int(10),
            registry_or_api_hint: "".into(),
            notes_zh: None,
            value_source_hint_zh: None,
            requires_restart: false,
            policy_may_lock: false,
        };
        assert!(validate_setting_value(&item, &SettingValue::Int(10)).is_ok());
        assert!(validate_setting_value(&item, &SettingValue::Int(99)).is_err());

        item.status = ImplementationStatus::ReadOnly;
        assert!(validate_setting_value(&item, &SettingValue::Int(10)).is_err());
    }
}
