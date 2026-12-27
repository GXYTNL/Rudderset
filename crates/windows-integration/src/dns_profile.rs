//! DNS profile parsing/validation (pure; testable on Linux).
//! Wire format:
//! - presets: dhcp | alidns | aliyun | cloudflare | google
//! - custom:  custom:V4PRIMARY[,V4SECONDARY][;v6:V6PRIMARY[,V6SECONDARY]]

use new_settings_domain::DomainError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DnsProfileSpec {
    Dhcp,
    Preset {
        primary_v4: &'static str,
        secondary_v4: Option<&'static str>,
        primary_v6: Option<&'static str>,
        secondary_v6: Option<&'static str>,
    },
    Custom {
        primary_v4: Option<String>,
        secondary_v4: Option<String>,
        primary_v6: Option<String>,
        secondary_v6: Option<String>,
    },
}

pub fn validate_ipv4(s: &str) -> Result<(), DomainError> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return Err(DomainError::ValidationFailed(format!("无效 IPv4: {s}")));
    }
    for p in parts {
        let n: u32 = p
            .parse()
            .map_err(|_| DomainError::ValidationFailed(format!("无效 IPv4: {s}")))?;
        if n > 255 {
            return Err(DomainError::ValidationFailed(format!("无效 IPv4: {s}")));
        }
    }
    Ok(())
}

pub fn validate_ipv6(s: &str) -> Result<(), DomainError> {
    let t = s.trim();
    if t.is_empty() || t.contains(' ') || !t.contains(':') {
        return Err(DomainError::ValidationFailed(format!("无效 IPv6: {s}")));
    }
    if t.matches("::").count() > 1 {
        return Err(DomainError::ValidationFailed(format!("无效 IPv6: {s}")));
    }
    let check_side = |side: &str| -> bool {
        if side.is_empty() {
            return true;
        }
        side.split(':').all(|g| {
            !g.is_empty()
                && g.len() <= 4
                && g.chars().all(|c| c.is_ascii_hexdigit())
        })
    };
    if let Some((a, b)) = t.split_once("::") {
        if check_side(a) && check_side(b) {
            return Ok(());
        }
    } else {
        let groups: Vec<&str> = t.split(':').collect();
        if groups.len() == 8 && groups.iter().all(|g| check_side(g)) {
            return Ok(());
        }
    }
    Err(DomainError::ValidationFailed(format!("无效 IPv6: {s}")))
}

pub fn parse_dns_profile(profile: &str) -> Result<DnsProfileSpec, DomainError> {
    let raw = profile.trim();
    if raw.is_empty() {
        return Err(DomainError::ValidationFailed("DNS 方案不能为空".into()));
    }
    let lower = raw.to_ascii_lowercase();
    if lower.starts_with("custom:") || lower.starts_with("custom;") {
        return parse_custom(raw);
    }
    match lower.as_str() {
        "dhcp" => Ok(DnsProfileSpec::Dhcp),
        "alidns" | "aliyun" => Ok(DnsProfileSpec::Preset {
            primary_v4: "223.5.5.5",
            secondary_v4: Some("223.6.6.6"),
            primary_v6: None,
            secondary_v6: None,
        }),
        "cloudflare" => Ok(DnsProfileSpec::Preset {
            primary_v4: "1.1.1.1",
            secondary_v4: Some("1.0.0.1"),
            primary_v6: Some("2606:4700:4700::1111"),
            secondary_v6: Some("2606:4700:4700::1001"),
        }),
        "google" => Ok(DnsProfileSpec::Preset {
            primary_v4: "8.8.8.8",
            secondary_v4: Some("8.8.4.4"),
            primary_v6: Some("2001:4860:4860::8888"),
            secondary_v6: Some("2001:4860:4860::8844"),
        }),
        "custom" => Err(DomainError::ValidationFailed(
            "请填写自定义 DNS 地址（格式 custom:首选[,备用][;v6:首选[,备用]]）".into(),
        )),
        other => Err(DomainError::ValidationFailed(format!(
            "未知 DNS 方案 '{other}'（dhcp|alidns|aliyun|cloudflare|google|custom:…）"
        ))),
    }
}

fn parse_custom(raw: &str) -> Result<DnsProfileSpec, DomainError> {
    let mut v4: Vec<String> = Vec::new();
    let mut v6: Vec<String> = Vec::new();
    for seg in raw.split(';') {
        let seg = seg.trim();
        if seg.is_empty() {
            continue;
        }
        if let Some(rest) = seg.strip_prefix("custom:") {
            for part in rest.split(',') {
                let p = part.trim();
                if p.is_empty() {
                    continue;
                }
                validate_ipv4(p)?;
                v4.push(p.to_string());
            }
        } else if let Some(rest) = seg
            .strip_prefix("v6:")
            .or_else(|| seg.strip_prefix("V6:"))
        {
            for part in rest.split(',') {
                let p = part.trim();
                if p.is_empty() {
                    continue;
                }
                validate_ipv6(p)?;
                v6.push(p.to_string());
            }
        } else if seg.eq_ignore_ascii_case("custom") {
            continue;
        } else {
            return Err(DomainError::ValidationFailed(format!(
                "无法解析自定义 DNS 段 '{seg}'"
            )));
        }
    }
    if v4.is_empty() && v6.is_empty() {
        return Err(DomainError::ValidationFailed(
            "自定义 DNS 至少需要一个 IPv4 或 IPv6 地址".into(),
        ));
    }
    if v4.len() > 2 || v6.len() > 2 {
        return Err(DomainError::ValidationFailed(
            "自定义 DNS 每族最多两个地址（首选+备用）".into(),
        ));
    }
    Ok(DnsProfileSpec::Custom {
        primary_v4: v4.first().cloned(),
        secondary_v4: v4.get(1).cloned(),
        primary_v6: v6.first().cloned(),
        secondary_v6: v6.get(1).cloned(),
    })
}

/// Infer a restorable profile token from a dns_profile_summary() string.
pub fn profile_from_summary(summary: &str) -> Option<String> {
    let lower = summary.to_ascii_lowercase();
    let mut ipv4s = Vec::new();
    for token in lower.split(|c: char| !c.is_ascii_digit() && c != '.') {
        if validate_ipv4(token).is_ok() {
            ipv4s.push(token.to_string());
        }
    }
    if ipv4s.is_empty() {
        if lower.contains("dhcp_or_none") || lower.contains("dhcp") {
            return Some("dhcp".into());
        }
        return None;
    }
    let set: std::collections::BTreeSet<_> = ipv4s.iter().cloned().collect();
    let presets: &[(&str, &[&str])] = &[
        ("alidns", &["223.5.5.5", "223.6.6.6"]),
        ("cloudflare", &["1.1.1.1", "1.0.0.1"]),
        ("google", &["8.8.8.8", "8.8.4.4"]),
    ];
    for (id, ips) in presets {
        if ips.iter().all(|ip| set.contains(*ip)) {
            return Some((*id).into());
        }
    }
    // Build custom from first two unique addresses observed.
    let mut uniq = Vec::new();
    for ip in ipv4s {
        if !uniq.contains(&ip) {
            uniq.push(ip);
        }
        if uniq.len() == 2 {
            break;
        }
    }
    Some(format!("custom:{}", uniq.join(",")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_presets() {
        assert!(matches!(parse_dns_profile("dhcp").unwrap(), DnsProfileSpec::Dhcp));
        let g = parse_dns_profile("google").unwrap();
        match g {
            DnsProfileSpec::Preset { primary_v4, secondary_v4, .. } => {
                assert_eq!(primary_v4, "8.8.8.8");
                assert_eq!(secondary_v4, Some("8.8.4.4"));
            }
            _ => panic!("expected preset"),
        }
    }

    #[test]
    fn parses_custom_v4_v6() {
        let s = parse_dns_profile("custom:1.1.1.1,1.0.0.1;v6:2606:4700:4700::1111").unwrap();
        match s {
            DnsProfileSpec::Custom {
                primary_v4,
                secondary_v4,
                primary_v6,
                secondary_v6,
            } => {
                assert_eq!(primary_v4.as_deref(), Some("1.1.1.1"));
                assert_eq!(secondary_v4.as_deref(), Some("1.0.0.1"));
                assert_eq!(primary_v6.as_deref(), Some("2606:4700:4700::1111"));
                assert!(secondary_v6.is_none());
            }
            _ => panic!("expected custom"),
        }
    }

    #[test]
    fn rejects_bad_custom() {
        assert!(parse_dns_profile("custom:").is_err());
        assert!(parse_dns_profile("custom:999.1.1.1").is_err());
        assert!(parse_dns_profile("custom:1.1.1.1;v6:not-an-ip").is_err());
        assert!(parse_dns_profile("custom").is_err());
    }

    #[test]
    fn summary_inference() {
        let s = "dns_profile: WLAN:[8.8.8.8,8.8.4.4] || 以太网:[dhcp_or_none]";
        assert_eq!(profile_from_summary(s).as_deref(), Some("google"));
        let s2 = "dns_profile: WLAN:[114.114.114.114,8.8.8.8]";
        assert!(profile_from_summary(s2).unwrap().starts_with("custom:"));
        let s3 = "dns_profile: Loopback:[dhcp_or_none]";
        assert_eq!(profile_from_summary(s3).as_deref(), Some("dhcp"));
    }
}
