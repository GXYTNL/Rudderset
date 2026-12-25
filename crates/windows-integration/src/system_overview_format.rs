//! Pure formatting helpers for the system overview.
//!
//! Kept free of Windows-only APIs so the Windows 10 to Windows 11 product-name
//! normalization and the security-status wording can be unit tested on Linux.

/// Microsoft keeps ProductName as "Windows 10 ..." in the registry on Windows 11.
/// Builds 22000 and newer are Windows 11, so rewrite the leading product name.
pub fn normalize_windows_product_name(product_name: &str, build: u32) -> String {
    let name = product_name.trim();
    if build >= 22000 {
        if let Some(rest) = name.strip_prefix("Windows 10") {
            return format!("Windows 11{rest}");
        }
        if name.is_empty() {
            return "Windows 11".to_string();
        }
    } else if name.is_empty() && build > 0 {
        return "Windows 10".to_string();
    }
    if name.is_empty() {
        "Windows".to_string()
    } else {
        name.to_string()
    }
}

/// Values read from HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion.
#[derive(Debug, Clone, Default)]
pub struct WindowsVersionFields {
    pub product_name: Option<String>,
    pub display_version: Option<String>,
    pub release_id: Option<String>,
    pub current_build: Option<String>,
    pub ubr: Option<u32>,
}

fn clean(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn build_number(fields: &WindowsVersionFields) -> Option<(String, u32)> {
    let raw = clean(&fields.current_build)?;
    let num = raw.parse::<u32>().unwrap_or(0);
    Some((raw, num))
}

fn build_label(fields: &WindowsVersionFields) -> Option<String> {
    let (raw, _) = build_number(fields)?;
    Some(match fields.ubr {
        Some(ubr) => format!("{raw}.{ubr}"),
        None => raw,
    })
}

fn version_label(fields: &WindowsVersionFields) -> Option<String> {
    clean(&fields.display_version).or_else(|| clean(&fields.release_id))
}

/// Returns (os_name, os_version), e.g.
/// ("Windows 11 Home China 24H2 (26100.4652)", "24H2 (Build 26100.4652)").
/// Falls back gracefully when registry values are missing.
pub fn format_windows_os_labels(
    fields: &WindowsVersionFields,
    fallback_name: &str,
    fallback_version: &str,
) -> (String, String) {
    let build_num = build_number(fields).map(|(_, n)| n).unwrap_or(0);
    let product = match clean(&fields.product_name) {
        Some(p) => normalize_windows_product_name(&p, build_num),
        None if build_num > 0 => normalize_windows_product_name("", build_num),
        None => fallback_name.trim().to_string(),
    };
    let version = version_label(fields);
    let build = build_label(fields);

    let mut os_name = product;
    if let Some(v) = &version {
        os_name.push(' ');
        os_name.push_str(v);
    }
    if let Some(b) = &build {
        os_name.push_str(&format!(" ({b})"));
    }

    let os_version = match (version, build) {
        (Some(v), Some(b)) => format!("{v} (Build {b})"),
        (Some(v), None) => v,
        (None, Some(b)) => format!("Build {b}"),
        (None, None) => fallback_version.trim().to_string(),
    };
    (os_name, os_version)
}

/// Summarize the three firewall profiles. None means the EnableFirewall
/// value was absent; Windows treats an absent value as enabled. If no profile
/// could be read at all, report unknown instead of guessing.
pub fn describe_firewall(profiles: [Option<u32>; 3]) -> String {
    if profiles.iter().all(Option::is_none) {
        return "状态未知（未能读取防火墙配置）".to_string();
    }
    let names = ["域", "专用", "公用"];
    let enabled: Vec<&str> = profiles
        .iter()
        .enumerate()
        .filter(|(_, v)| v.map(|x| x != 0).unwrap_or(true))
        .map(|(i, _)| names[i])
        .collect();
    match enabled.len() {
        3 => "已启用（域/专用/公用全部开启）".to_string(),
        0 => "已关闭（域/专用/公用全部关闭）".to_string(),
        n => format!("部分关闭（{n}/3 配置开启：{}）", enabled.join("、")),
    }
}

/// Describe the UAC slider level from the Policies\System values.
pub fn describe_uac(
    enable_lua: Option<u32>,
    consent_admin: Option<u32>,
    secure_desktop: Option<u32>,
) -> String {
    if enable_lua.is_none() && consent_admin.is_none() && secure_desktop.is_none() {
        return "状态未知（未能读取 UAC 配置）".to_string();
    }
    if enable_lua == Some(0) {
        return "已关闭（EnableLUA = 0）".to_string();
    }
    // Windows defaults when a value is absent.
    let consent = consent_admin.unwrap_or(5);
    let secure = secure_desktop.unwrap_or(1) != 0;
    match (consent, secure) {
        (0, _) => "从不通知".to_string(),
        (1, true) => "始终通知（需要管理员凭据，安全桌面）".to_string(),
        (1, false) => "始终通知（需要管理员凭据，不降低亮度）".to_string(),
        (2, true) => "始终通知".to_string(),
        (2, false) => "始终通知（不降低亮度）".to_string(),
        (3, _) => "始终通知（需要管理员凭据，不降低亮度）".to_string(),
        (4, _) => "仅应用更改时通知（不降低亮度）".to_string(),
        (5, true) => "默认（仅应用更改时在安全桌面通知）".to_string(),
        (5, false) => "仅应用更改时通知（不降低亮度）".to_string(),
        (other, _) => format!("自定义（ConsentPromptBehaviorAdmin = {other}）"),
    }
}

/// Describe Microsoft Defender real-time protection from registry state.
pub fn describe_defender(
    policy_disable_antispyware: Option<u32>,
    policy_disable_realtime: Option<u32>,
    realtime_disabled: Option<u32>,
    windefend_start: Option<u32>,
) -> String {
    if policy_disable_antispyware == Some(1) {
        return "已关闭（策略禁用 Microsoft Defender 防病毒）".to_string();
    }
    if policy_disable_realtime == Some(1) {
        return "实时保护已关闭（策略禁用）".to_string();
    }
    if windefend_start == Some(4) {
        return "已关闭（WinDefend 服务已禁用）".to_string();
    }
    if realtime_disabled == Some(1) {
        return "实时保护已关闭".to_string();
    }
    if realtime_disabled.is_some() || windefend_start.is_some() || policy_disable_realtime.is_some()
    {
        return "实时保护已启用".to_string();
    }
    "状态未知（未能读取 Defender 配置）".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_11_build_rewrites_windows_10_product_name() {
        assert_eq!(
            normalize_windows_product_name("Windows 10 Home China", 26100),
            "Windows 11 Home China"
        );
        assert_eq!(
            normalize_windows_product_name("Windows 10 Pro", 22000),
            "Windows 11 Pro"
        );
    }

    #[test]
    fn windows_10_build_keeps_product_name() {
        assert_eq!(
            normalize_windows_product_name("Windows 10 Pro", 19045),
            "Windows 10 Pro"
        );
        assert_eq!(
            normalize_windows_product_name("Windows 10 Home", 21999),
            "Windows 10 Home"
        );
    }

    #[test]
    fn already_windows_11_name_is_unchanged() {
        assert_eq!(
            normalize_windows_product_name("Windows 11 Home", 22631),
            "Windows 11 Home"
        );
    }

    #[test]
    fn formats_full_windows_11_labels() {
        let fields = WindowsVersionFields {
            product_name: Some("Windows 10 Home China".into()),
            display_version: Some("24H2".into()),
            release_id: None,
            current_build: Some("26100".into()),
            ubr: Some(4652),
        };
        let (name, version) = format_windows_os_labels(&fields, "Windows", "10.0");
        assert_eq!(name, "Windows 11 Home China 24H2 (26100.4652)");
        assert_eq!(version, "24H2 (Build 26100.4652)");
    }

    #[test]
    fn missing_registry_values_fall_back() {
        let fields = WindowsVersionFields {
            product_name: Some("Windows 10 Pro".into()),
            current_build: Some("26100".into()),
            ..Default::default()
        };
        let (name, version) = format_windows_os_labels(&fields, "Windows", "10.0");
        assert_eq!(name, "Windows 11 Pro (26100)");
        assert_eq!(version, "Build 26100");

        let empty = WindowsVersionFields::default();
        let (name, version) = format_windows_os_labels(&empty, "Windows", "10.0");
        assert_eq!(name, "Windows");
        assert_eq!(version, "10.0");
    }

    #[test]
    fn firewall_wording() {
        assert_eq!(
            describe_firewall([Some(1), Some(1), None]),
            "已启用（域/专用/公用全部开启）"
        );
        assert_eq!(
            describe_firewall([Some(1), Some(0), Some(1)]),
            "部分关闭（2/3 配置开启：域、公用）"
        );
        assert_eq!(
            describe_firewall([Some(0), Some(0), Some(0)]),
            "已关闭（域/专用/公用全部关闭）"
        );
        assert!(describe_firewall([None, None, None]).starts_with("状态未知"));
    }

    #[test]
    fn uac_wording() {
        assert_eq!(
            describe_uac(Some(0), Some(5), Some(1)),
            "已关闭（EnableLUA = 0）"
        );
        assert_eq!(describe_uac(Some(1), Some(2), Some(1)), "始终通知");
        assert_eq!(
            describe_uac(Some(1), Some(5), Some(1)),
            "默认（仅应用更改时在安全桌面通知）"
        );
        assert_eq!(
            describe_uac(Some(1), Some(5), Some(0)),
            "仅应用更改时通知（不降低亮度）"
        );
        assert_eq!(describe_uac(Some(1), Some(0), Some(0)), "从不通知");
        assert_eq!(
            describe_uac(Some(1), None, None),
            "默认（仅应用更改时在安全桌面通知）"
        );
        assert!(describe_uac(None, None, None).starts_with("状态未知"));
    }

    #[test]
    fn defender_wording_never_fabricates() {
        assert_eq!(
            describe_defender(None, None, Some(0), Some(2)),
            "实时保护已启用"
        );
        assert_eq!(
            describe_defender(None, None, Some(1), Some(2)),
            "实时保护已关闭"
        );
        assert_eq!(
            describe_defender(None, Some(1), Some(0), Some(2)),
            "实时保护已关闭（策略禁用）"
        );
        assert_eq!(
            describe_defender(None, None, None, Some(4)),
            "已关闭（WinDefend 服务已禁用）"
        );
        assert_eq!(describe_defender(None, None, None, Some(2)), "实时保护已启用");
        assert!(describe_defender(None, None, None, None).starts_with("状态未知"));
    }
}
