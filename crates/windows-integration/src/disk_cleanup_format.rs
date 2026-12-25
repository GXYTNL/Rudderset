//! Disk Cleanup category listing helpers (no Windows APIs, no deletes).

/// Build a disk_cleanup summary from VolumeCaches key/display pairs.
/// Listing categories is the in-app feature; cleanmgr interactive UI is fallback only.
/// Destructive purge is intentionally not represented here.
pub fn format_disk_cleanup_summary(categories: &[(String, String)]) -> String {
    const MAX: usize = 64;
    let truncated = categories.len() > MAX;
    let shown = if truncated {
        &categories[..MAX]
    } else {
        categories
    };
    let items = if shown.is_empty() {
        "(none)".to_string()
    } else {
        shown
            .iter()
            .map(|(k, d)| {
                let disp = if d.trim().is_empty() { k.as_str() } else { d.as_str() };
                format!("{k}|{disp}")
            })
            .collect::<Vec<_>>()
            .join("||")
    };
    format!(
        "disk_cleanup: categories={} truncated={} items={} ; note=VolumeCaches_scan_only; open=cleanmgr_interactive_fallback; purge_not_implemented",
        categories.len(),
        if truncated { 1 } else { 0 },
        items
    )
}

/// Parse `items=` pipe rows from a disk_cleanup summary into (key, display) pairs.
pub fn parse_disk_cleanup_categories(summary: &str) -> Vec<(String, String)> {
    let Some(idx) = summary.find("items=") else {
        return Vec::new();
    };
    let after = &summary[idx + "items=".len()..];
    let end = after
        .find(" ;")
        .or_else(|| after.find("; "))
        .unwrap_or(after.len());
    let raw = after[..end].trim().trim_matches(';');
    if raw.is_empty() || raw == "(none)" {
        return Vec::new();
    }
    raw.split("||")
        .filter_map(|row| {
            let row = row.trim();
            if row.is_empty() {
                return None;
            }
            let mut parts = row.splitn(2, '|');
            let key = parts.next()?.trim().to_string();
            let disp = parts.next().unwrap_or("").trim().to_string();
            if key.is_empty() {
                None
            } else {
                Some((key, disp))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_lists_categories_and_marks_no_purge() {
        let s = format_disk_cleanup_summary(&[
            ("Temporary Files".into(), "Temporary Files".into()),
            ("Thumbnail Cache".into(), "@cleanmgr.exe,-100".into()),
        ]);
        assert!(s.contains("categories=2"), "{s}");
        assert!(s.contains("Temporary Files|Temporary Files"), "{s}");
        assert!(s.contains("Thumbnail Cache|@cleanmgr.exe,-100"), "{s}");
        assert!(s.contains("VolumeCaches_scan_only"), "{s}");
        assert!(s.contains("cleanmgr_interactive_fallback"), "{s}");
        assert!(s.contains("purge_not_implemented"), "{s}");
        let parsed = parse_disk_cleanup_categories(&s);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].0, "Temporary Files");
    }

    #[test]
    fn empty_categories() {
        let s = format_disk_cleanup_summary(&[]);
        assert!(s.contains("items=(none)"), "{s}");
        assert!(parse_disk_cleanup_categories(&s).is_empty());
    }
}
