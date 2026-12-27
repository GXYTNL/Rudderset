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
            } else if (item.id == "network.dns_profile" || item.id == "network.dns_custom")
                && (s.starts_with("custom:") || s.starts_with("custom;"))
            {
                validate_dns_custom_payload(s)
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


fn validate_dns_custom_payload(raw: &str) -> Result<(), DomainError> {
    let mut saw = false;
    for seg in raw.split(';') {
        let seg = seg.trim();
        if seg.is_empty() {
            continue;
        }
        if let Some(rest) = seg.strip_prefix("custom:") {
            for part in rest.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                if !is_ipv4(part) {
                    return Err(DomainError::ValidationFailed(format!("无效 IPv4 DNS: {part}")));
                }
                saw = true;
            }
        } else if let Some(rest) = seg.strip_prefix("v6:").or_else(|| seg.strip_prefix("V6:")) {
            for part in rest.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                if !is_ipv6_light(part) {
                    return Err(DomainError::ValidationFailed(format!("无效 IPv6 DNS: {part}")));
                }
                saw = true;
            }
        } else {
            return Err(DomainError::ValidationFailed(format!(
                "无法解析自定义 DNS 段 '{seg}'"
            )));
        }
    }
    if !saw {
        return Err(DomainError::ValidationFailed(
            "自定义 DNS 至少需要一个 IPv4 或 IPv6 地址".into(),
        ));
    }
    Ok(())
}

fn is_ipv4(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    parts.iter().all(|p| p.parse::<u32>().ok().is_some_and(|n| n <= 255))
}

fn is_ipv6_light(s: &str) -> bool {
    if s.is_empty() || s.contains(' ') || !s.contains(':') {
        return false;
    }
    if s.matches("::").count() > 1 {
        return false;
    }
    let check = |side: &str| {
        side.is_empty()
            || side.split(':').all(|g| {
                !g.is_empty() && g.len() <= 4 && g.chars().all(|c| c.is_ascii_hexdigit())
            })
    };
    if let Some((a, b)) = s.split_once("::") {
        check(a) && check(b)
    } else {
        let groups: Vec<&str> = s.split(':').collect();
        groups.len() == 8 && groups.iter().all(|g| check(g))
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

    #[test]
    fn accepts_custom_dns_payload_for_dns_settings() {
        let item = SettingItem {
            id: "network.dns_profile".into(),
            title_zh: "DNS".into(),
            title_en: "DNS".into(),
            description_zh: "".into(),
            category: SettingCategory::NetworkAndInternet,
            subcategory_zh: "".into(),
            subcategory_en: "".into(),
            pinyin: "dns".into(),
            pinyin_initials: "dns".into(),
            aliases: vec![],
            tags: vec![],
            ms_settings_uri: None,
            status: ImplementationStatus::Managed,
            risk_level: RiskLevel::High,
            permission_scope: PermissionScope::Admin,
            recoverable: true,
            advanced_only: false,
            control: SettingControl::Select {
                options: vec![new_settings_domain::SelectOption {
                    value: "dhcp".into(),
                    label_zh: "DHCP".into(),
                    label_en: "DHCP".into(),
                }],
            },
            default_value: SettingValue::String("dhcp".into()),
            registry_or_api_hint: "".into(),
            notes_zh: None,
            value_source_hint_zh: None,
            requires_restart: false,
            policy_may_lock: false,
        };
        assert!(validate_setting_value(
            &item,
            &SettingValue::String("custom:1.1.1.1,1.0.0.1".into())
        )
        .is_ok());
        assert!(validate_setting_value(
            &item,
            &SettingValue::String("custom:1.1.1.1;v6:2606:4700:4700::1111".into())
        )
        .is_ok());
        assert!(validate_setting_value(&item, &SettingValue::String("custom:".into())).is_err());
        assert!(validate_setting_value(&item, &SettingValue::String("custom:999.1.1.1".into())).is_err());
    }
}
