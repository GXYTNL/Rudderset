//! Parse/update HKCU DirectX UserGpuPreferences `DirectXUserGlobalSettings` REG_SZ.
//! Format: semicolon-separated `Key=0|1` pairs (AutoHDREnable, SwapEffectUpgradeEnable, VRROptimizeEnable).
//! Pure string helpers so Linux CI can verify without Windows registry.

#![allow(dead_code)]

/// Read a 0/1 flag from a DirectXUserGlobalSettings string. Missing key => false.
pub fn get_flag(settings: &str, key: &str) -> bool {
    parse_pairs(settings)
        .into_iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v == "1")
        .unwrap_or(false)
}

/// Set or insert a 0/1 flag, preserving other keys and relative order.
pub fn set_flag(settings: &str, key: &str, on: bool) -> String {
    let want = if on { "1" } else { "0" };
    let mut pairs = parse_pairs(settings);
    let mut found = false;
    for (k, v) in pairs.iter_mut() {
        if k.eq_ignore_ascii_case(key) {
            *v = want.to_string();
            found = true;
            break;
        }
    }
    if !found {
        pairs.push((key.to_string(), want.to_string()));
    }
    format_pairs(&pairs)
}

fn parse_pairs(settings: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in settings.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim();
        if k.is_empty() {
            continue;
        }
        out.push((k.to_string(), v.to_string()));
    }
    out
}

fn format_pairs(pairs: &[(String, String)]) -> String {
    if pairs.is_empty() {
        return String::new();
    }
    let mut s = pairs
        .iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join(";");
    s.push(';');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_flag_is_off() {
        assert!(!get_flag("", "AutoHDREnable"));
        assert!(!get_flag("SwapEffectUpgradeEnable=1;", "AutoHDREnable"));
    }

    #[test]
    fn reads_existing_flags() {
        let s = "AutoHDREnable=1;SwapEffectUpgradeEnable=0;VRROptimizeEnable=1;";
        assert!(get_flag(s, "AutoHDREnable"));
        assert!(!get_flag(s, "SwapEffectUpgradeEnable"));
        assert!(get_flag(s, "VRROptimizeEnable"));
    }

    #[test]
    fn set_flag_updates_and_preserves() {
        let s = "AutoHDREnable=0;SwapEffectUpgradeEnable=1;";
        let s2 = set_flag(s, "AutoHDREnable", true);
        assert!(get_flag(&s2, "AutoHDREnable"));
        assert!(get_flag(&s2, "SwapEffectUpgradeEnable"));
        let s3 = set_flag(&s2, "VRROptimizeEnable", true);
        assert!(get_flag(&s3, "VRROptimizeEnable"));
        assert!(get_flag(&s3, "SwapEffectUpgradeEnable"));
        let s4 = set_flag(&s3, "SwapEffectUpgradeEnable", false);
        assert!(!get_flag(&s4, "SwapEffectUpgradeEnable"));
        assert!(get_flag(&s4, "AutoHDREnable"));
    }

    #[test]
    fn set_flag_on_empty_creates_entry() {
        let s = set_flag("", "VRROptimizeEnable", true);
        assert_eq!(s, "VRROptimizeEnable=1;");
        assert!(get_flag(&s, "VRROptimizeEnable"));
    }
}
