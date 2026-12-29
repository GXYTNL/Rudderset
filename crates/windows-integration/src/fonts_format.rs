//! Fonts summary formatting (registry enumeration lives in windows_managed_ops).

/// Build a fonts summary from registry display names (legacy/compact signature).
pub fn format_fonts_installed_summary(machine_names: &[String], user_names: &[String]) -> String {
    let machine_entries: Vec<(String, String)> = machine_names
        .iter()
        .map(|n| (n.clone(), String::new()))
        .collect();
    let user_entries: Vec<(String, String)> = user_names
        .iter()
        .map(|n| (n.clone(), String::new()))
        .collect();
    format_fonts_detailed_summary(&machine_entries, &user_entries)
}

/// Build a rich fonts summary with scope (`system`/`user`) and file path for the in-app Font Manager.
/// Keeps `names=...` for backward compatibility alongside `items=name|scope|file||...`.
pub fn format_fonts_detailed_summary(
    machine_entries: &[(String, String)],
    user_entries: &[(String, String)],
) -> String {
    let mut machine: Vec<(String, String)> = machine_entries
        .iter()
        .map(|(n, f)| (sanitize_part(n), sanitize_part(f)))
        .filter(|(n, _)| !n.is_empty())
        .collect();
    let mut user: Vec<(String, String)> = user_entries
        .iter()
        .map(|(n, f)| (sanitize_part(n), sanitize_part(f)))
        .filter(|(n, _)| !n.is_empty())
        .collect();
    machine.sort_by_key(|(n, _)| n.to_ascii_lowercase());
    machine.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
    user.sort_by_key(|(n, _)| n.to_ascii_lowercase());
    user.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));

    // Combine with user entries preferred if same name exists in both
    let mut combined: Vec<(String, &'static str, String)> = Vec::new();
    for (n, f) in &user {
        combined.push((n.clone(), "user", f.clone()));
    }
    for (n, f) in &machine {
        if !combined.iter().any(|(en, _, _)| en.eq_ignore_ascii_case(n)) {
            combined.push((n.clone(), "system", f.clone()));
        }
    }
    combined.sort_by_key(|(n, _, _)| n.to_ascii_lowercase());

    const MAX_NAMES: usize = 400;
    let truncated = combined.len() > MAX_NAMES;
    let shown = if truncated {
        &combined[..MAX_NAMES]
    } else {
        &combined[..]
    };
    let items_str = shown
        .iter()
        .map(|(n, scope, file)| format!("{n}|{scope}|{file}"))
        .collect::<Vec<_>>()
        .join("||");
    let names_str = shown
        .iter()
        .map(|(n, _, _)| n.as_str())
        .collect::<Vec<_>>()
        .join("||");
    format!(
        "fonts_installed: machine={} user={} total={} truncated={} ; items={} ; names={} ; note=in_app_font_manager;folder_open_is_fallback_only",
        machine.len(),
        user.len(),
        combined.len(),
        if truncated { 1 } else { 0 },
        items_str,
        names_str
    )
}

fn sanitize_part(s: &str) -> String {
    s.replace(['|', ';', '\r', '\n'], " ").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::{format_fonts_detailed_summary, format_fonts_installed_summary};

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

    #[test]
    fn fonts_detailed_summary_includes_scope_and_file() {
        let s = format_fonts_detailed_summary(
            &[("Segoe UI (TrueType)".into(), "segoeui.ttf".into())],
            &[("JetBrains Mono (TrueType)".into(), "C:\\Users\\u\\AppData\\Local\\Microsoft\\Windows\\Fonts\\JetBrainsMono.ttf".into())],
        );
        assert!(s.contains("Segoe UI (TrueType)|system|segoeui.ttf"), "{s}");
        assert!(s.contains("JetBrains Mono (TrueType)|user|"), "{s}");
    }
}
