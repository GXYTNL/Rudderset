//! Pure formatting, parsing, and validation helpers for the 0.1.7 in-app native panels:
//! Focus Assist / Focus Session, Xbox Networking, Troubleshooters, Startup Apps, and Installed Apps.
//! Compiles on both Linux and Windows for full unit-test coverage.

/// Validate and normalize Focus Assist mode.
pub fn normalize_focus_assist_mode(raw: &str) -> Option<&'static str> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "off" | "0" | "disabled" => Some("off"),
        "priority" | "dnd" | "do_not_disturb" | "1" => Some("priority"),
        "alarms" | "alarms_only" | "2" => Some("alarms"),
        _ => None,
    }
}

/// Derive Focus Assist mode from the two Windows Notification registry DWORDs.
pub fn focus_assist_mode_from_reg(toasts_enabled: u32, critical_above_lock: u32) -> &'static str {
    if toasts_enabled != 0 {
        "off"
    } else if critical_above_lock == 0 {
        "alarms"
    } else {
        "priority"
    }
}

/// Map Focus Assist mode to (NOC_GLOBAL_SETTING_TOASTS_ENABLED, NOC_GLOBAL_SETTING_ALLOW_CRITICAL_TOASTS_ABOVE_LOCK).
pub fn focus_assist_reg_values(mode: &str) -> Option<(u32, u32)> {
    match normalize_focus_assist_mode(mode)? {
        "off" => Some((1, 1)),
        "priority" => Some((0, 1)),
        "alarms" => Some((0, 0)),
        _ => None,
    }
}

/// Format Focus Session status summary.
pub fn format_focus_session_summary(
    duration_min: u32,
    active: bool,
    end_at_epoch: u64,
    prev_dnd: &str,
) -> String {
    let clamped = duration_min.clamp(5, 240);
    let prev = normalize_focus_assist_mode(prev_dnd).unwrap_or("off");
    format!(
        "focus_session: duration={clamped}; active={}; end_at={end_at_epoch}; prev_dnd={prev}; note=in_app_focus_session",
        if active { 1 } else { 0 }
    )
}

/// Parse a Focus Session duration (5..=240 minutes).
pub fn parse_focus_duration(raw: &str) -> Option<u32> {
    let mins: u32 = raw.trim().parse().ok()?;
    if (5..=240).contains(&mins) {
        Some(mins)
    } else {
        None
    }
}

/// Parse `netsh interface teredo show state` stdout into (teredo_state, nat_type).
pub fn parse_teredo_output(stdout: &str) -> (String, String) {
    let mut state = "unknown".to_string();
    let mut nat = "unknown".to_string();
    for line in stdout.lines() {
        let lower = line.to_ascii_lowercase();
        if let Some((_, rhs)) = line.split_once(':') {
            let val = rhs.trim().to_ascii_lowercase();
            if lower.contains("state") || line.contains("状态") {
                if val.contains("qualified") || val.contains("合格") {
                    state = "qualified".into();
                } else if val.contains("dormant") || val.contains("休眠") {
                    state = "dormant".into();
                } else if val.contains("disabled") || val.contains("已禁用") || val.contains("禁用") {
                    state = "disabled".into();
                } else if val.contains("offline") || val.contains("脱机") {
                    state = "offline".into();
                } else if !val.is_empty() {
                    state = val.split_whitespace().next().unwrap_or("unknown").to_string();
                }
            } else if lower.contains("nat") {
                if val.contains("cone") || val.contains("open") || val.contains("开放") || val.contains("none") {
                    nat = "open".into();
                } else if val.contains("restricted") || val.contains("moderate") || val.contains("中等") {
                    nat = "moderate".into();
                } else if val.contains("symmetric") || val.contains("strict") || val.contains("严格") {
                    nat = "strict".into();
                } else if !val.is_empty() {
                    nat = val.split_whitespace().next().unwrap_or("unknown").to_string();
                }
            }
        }
    }
    (state, nat)
}

/// Format Xbox Networking summary.
pub fn format_xbox_networking_summary(
    internet_ok: bool,
    xbox_live_ok: bool,
    teredo: &str,
    nat: &str,
    services: &[(&str, &str)],
    note: &str,
) -> String {
    let svc_str = services
        .iter()
        .map(|(k, v)| format!("{k}:{v}"))
        .collect::<Vec<_>>()
        .join("|");
    format!(
        "xbox_networking: internet={}; xbox_live={}; teredo={}; nat={}; services={}; note={}",
        if internet_ok { "ok" } else { "fail" },
        if xbox_live_ok { "ok" } else { "fail" },
        sanitize_field(teredo),
        sanitize_field(nat),
        svc_str,
        sanitize_field(note)
    )
}

/// Format Troubleshooter diagnostic/repair summary.
/// Each check is (status: "pass" | "warn" | "fail", name, detail).
pub fn format_troubleshoot_summary(
    pack: &str,
    mode: &str,
    checks: &[(String, String, String)],
    note: &str,
) -> String {
    let checks_str = if checks.is_empty() {
        "(none)".to_string()
    } else {
        checks
            .iter()
            .map(|(st, name, detail)| {
                format!(
                    "{}|{}|{}",
                    sanitize_pipe(st),
                    sanitize_pipe(name),
                    sanitize_pipe(detail)
                )
            })
            .collect::<Vec<_>>()
            .join("||")
    };
    format!(
        "troubleshoot: pack={}; mode={}; checks={} ; note={}",
        sanitize_field(pack),
        sanitize_field(mode),
        checks_str,
        sanitize_field(note)
    )
}

/// Format Startup Items summary for in-app `apps.startup_impact_view`.
/// Each row is (id, enabled, name, publisher, command, impact, can_toggle).
pub fn format_startup_items_summary(
    rows: &[(String, bool, String, String, String, String, bool)],
) -> String {
    const MAX: usize = 200;
    let shown = if rows.len() > MAX { &rows[..MAX] } else { rows };
    let items = if shown.is_empty() {
        "(none)".to_string()
    } else {
        shown
            .iter()
            .map(|(id, en, name, publisher, cmd, impact, can_toggle)| {
                format!(
                    "{}|{}|{}|{}|{}|{}|{}",
                    sanitize_pipe(id),
                    if *en { 1 } else { 0 },
                    sanitize_pipe(name),
                    sanitize_pipe(publisher),
                    sanitize_pipe(cmd),
                    sanitize_pipe(impact),
                    if *can_toggle { 1 } else { 0 }
                )
            })
            .collect::<Vec<_>>()
            .join("||")
    };
    format!(
        "startup_items: count={}; items={} ; note=in_app_startup_manager",
        rows.len(),
        items
    )
}

/// Format Installed Apps summary for in-app `apps.installed_apps_uri`.
/// Each row is (name, version, publisher, has_uninstall).
pub fn format_installed_apps_summary(rows: &[(String, String, String, bool)]) -> String {
    const MAX: usize = 300;
    let shown = if rows.len() > MAX { &rows[..MAX] } else { rows };
    let items = if shown.is_empty() {
        "(none)".to_string()
    } else {
        shown
            .iter()
            .map(|(name, ver, pub_name, can_uninstall)| {
                format!(
                    "{}|{}|{}|{}",
                    sanitize_pipe(name),
                    sanitize_pipe(ver),
                    sanitize_pipe(pub_name),
                    if *can_uninstall { 1 } else { 0 }
                )
            })
            .collect::<Vec<_>>()
            .join("||")
    };
    format!(
        "installed_apps: count={}; items={} ; note=in_app_installed_apps",
        rows.len(),
        items
    )
}

/// Build the 12-byte Windows `StartupApproved` REG_BINARY value.
/// Byte 0 = 0x02 means enabled; 0x03 means disabled (same layout as Task Manager / Win11 Settings).
pub fn startup_approved_bytes(enabled: bool) -> [u8; 12] {
    let mut b = [0u8; 12];
    b[0] = if enabled { 0x02 } else { 0x03 };
    b
}

fn sanitize_field(s: &str) -> String {
    s.replace([';', '\r', '\n'], " ").trim().to_string()
}

fn sanitize_pipe(s: &str) -> String {
    s.replace(['|', ';', '\r', '\n'], " ").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_assist_roundtrip() {
        for mode in ["off", "priority", "alarms"] {
            let (t, c) = focus_assist_reg_values(mode).unwrap();
            assert_eq!(focus_assist_mode_from_reg(t, c), mode);
        }
        assert!(normalize_focus_assist_mode("invalid").is_none());
    }

    #[test]
    fn focus_session_format_clamps_and_parses() {
        assert_eq!(parse_focus_duration("25"), Some(25));
        assert_eq!(parse_focus_duration("3"), None);
        assert_eq!(parse_focus_duration("300"), None);
        let s = format_focus_session_summary(45, true, 1700000000, "off");
        assert!(s.contains("duration=45"));
        assert!(s.contains("active=1"));
        assert!(s.contains("prev_dnd=off"));
    }

    #[test]
    fn teredo_output_parses_english_and_chinese() {
        let sample = "Teredo Parameters
Type : enterpriseclient
State : qualified
NAT : cone
";
        assert_eq!(parse_teredo_output(sample), ("qualified".into(), "open".into()));

        let zh = "Teredo 参数
状态 : 休眠
NAT : symmetric
";
        assert_eq!(parse_teredo_output(zh), ("dormant".into(), "strict".into()));
    }

    #[test]
    fn startup_approved_bytes_matches_decoder() {
        assert!(crate::advanced_inventory::startup_approved_enabled(Some(&startup_approved_bytes(true))));
        assert!(!crate::advanced_inventory::startup_approved_enabled(Some(&startup_approved_bytes(false))));
    }

    #[test]
    fn formatters_emit_expected_headers() {
        let t = format_troubleshoot_summary(
            "network",
            "diagnose",
            &[("pass".into(), "DNS".into(), "ok".into())],
            "all_good",
        );
        assert!(t.starts_with("troubleshoot: pack=network; mode=diagnose;"));
        assert!(t.contains("pass|DNS|ok"));

        let s = format_startup_items_summary(&[(
            r"hkcu\run::edge".into(),
            true,
            "Edge".into(),
            "HKCU Run".into(),
            "msedge.exe".into(),
            "低".into(),
            true,
        )]);
        assert!(s.starts_with("startup_items: count=1;"));
        assert!(s.contains(r"hkcu\run::edge|1|Edge|HKCU Run|msedge.exe|低"));

        let a = format_installed_apps_summary(&[(
            "7-Zip".into(),
            "24.09".into(),
            "Igor Pavlov".into(),
            true,
        )]);
        assert!(a.starts_with("installed_apps: count=1;"));
        assert!(a.contains("7-Zip|24.09|Igor Pavlov|1"));
    }
}
