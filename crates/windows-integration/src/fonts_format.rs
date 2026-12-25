//! Fonts summary formatting (registry enumeration lives in windows_managed_ops).

/// Build a fonts summary from registry display names.
/// `open` / Fonts folder is only a labeled fallback — listing names is the in-app feature.
pub fn format_fonts_installed_summary(machine_names: &[String], user_names: &[String]) -> String {
    let mut machine: Vec<String> = machine_names
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let mut user: Vec<String> = user_names
        .iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    machine.sort_by_key(|s| s.to_ascii_lowercase());
    machine.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    user.sort_by_key(|s| s.to_ascii_lowercase());
    user.dedup_by(|a, b| a.eq_ignore_ascii_case(b));

    let mut names = machine.clone();
    for n in &user {
        if !names.iter().any(|m| m.eq_ignore_ascii_case(n)) {
            names.push(n.clone());
        }
    }
    names.sort_by_key(|s| s.to_ascii_lowercase());

    const MAX_NAMES: usize = 400;
    let truncated = names.len() > MAX_NAMES;
    let shown = if truncated {
        &names[..MAX_NAMES]
    } else {
        &names[..]
    };
    format!(
        "fonts_installed: machine={} user={} total={} truncated={} ; names={} ; note=folder_open_is_fallback_only",
        machine.len(),
        user.len(),
        names.len(),
        if truncated { 1 } else { 0 },
        shown.join("||")
    )
}

#[cfg(test)]
mod tests {
    use super::format_fonts_installed_summary;

    #[test]
    fn fonts_summary_lists_names_and_marks_folder_fallback() {
        let s = format_fonts_installed_summary(
            &["Arial (TrueType)".into(), "Segoe UI (TrueType)".into()],
            &["My Font (TrueType)".into(), "Arial (TrueType)".into()],
        );
        assert!(s.contains("machine=2"), "{s}");
        assert!(s.contains("total=3"), "{s}");
        assert!(s.contains("Arial (TrueType)"), "{s}");
        assert!(s.contains("Segoe UI (TrueType)"), "{s}");
        assert!(s.contains("My Font (TrueType)"), "{s}");
        assert!(s.contains("folder_open_is_fallback_only"), "{s}");
        assert!(!s.contains("install/uninstall via folder or ClearType"));
    }
}
