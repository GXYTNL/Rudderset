#![cfg_attr(not(windows), allow(dead_code))]

//! Pure formatter for HKCU\...\Internet Settings\ProxyOverride `<local>` token.

pub fn proxy_override_has_local(raw: &str) -> bool {
    raw.split(';')
        .map(str::trim)
        .any(|part| part.eq_ignore_ascii_case("<local>"))
}

pub fn set_proxy_override_local(raw: &str, enable: bool) -> String {
    let mut parts: Vec<&str> = raw
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty() && !part.eq_ignore_ascii_case("<local>"))
        .collect();
    if enable {
        parts.push("<local>");
    }
    parts.join(";")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_and_toggles_local_preserving_hosts() {
        assert!(!proxy_override_has_local(""));
        assert!(!proxy_override_has_local("*.corp.local;10.*"));
        assert!(proxy_override_has_local("*.corp.local;<local>"));
        assert!(proxy_override_has_local("<LOCAL>"));

        assert_eq!(set_proxy_override_local("", true), "<local>");
        assert_eq!(
            set_proxy_override_local("*.corp.local;10.*", true),
            "*.corp.local;10.*;<local>"
        );
        assert_eq!(
            set_proxy_override_local("*.corp.local;<local>;10.*", false),
            "*.corp.local;10.*"
        );
        assert_eq!(set_proxy_override_local("<local>", false), "");
    }
}
