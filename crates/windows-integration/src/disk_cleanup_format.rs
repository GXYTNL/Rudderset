//! In-app Disk Cleanup category scan & clean summary formatting.

/// A single selectable Disk Cleanup category with its scanned byte size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskCleanupCategory {
    pub id: String,
    pub label: String,
    pub bytes: u64,
    pub requires_admin: bool,
}

/// Build an in-app disk_cleanup summary with real byte sizes and optional freed_bytes count.
pub fn format_disk_cleanup_v2_summary(
    categories: &[DiskCleanupCategory],
    freed_bytes: u64,
    note: &str,
) -> String {
    let total_bytes: u64 = categories.iter().map(|c| c.bytes).sum();
    let items = if categories.is_empty() {
        "(none)".to_string()
    } else {
        categories
            .iter()
            .map(|c| {
                format!(
                    "{}|{}|{}|{}",
                    c.id.replace(['|', ';'], ""),
                    c.label.replace(['|', ';'], " "),
                    c.bytes,
                    if c.requires_admin { 1 } else { 0 }
                )
            })
            .collect::<Vec<_>>()
            .join("||")
    };
    format!(
        "disk_cleanup: categories={} total_bytes={} freed_bytes={} items={} ; note={}",
        categories.len(),
        total_bytes,
        freed_bytes,
        items,
        note.replace([';', '\r', '\n'], " ").trim()
    )
}

/// Legacy helper kept for compatibility.
pub fn format_disk_cleanup_summary(categories: &[(String, String)]) -> String {
    let cats: Vec<DiskCleanupCategory> = categories
        .iter()
        .map(|(k, d)| DiskCleanupCategory {
            id: k.clone(),
            label: if d.trim().is_empty() { k.clone() } else { d.clone() },
            bytes: 0,
            requires_admin: false,
        })
        .collect();
    format_disk_cleanup_v2_summary(&cats, 0, "in_app_disk_cleanup")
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
            let mut parts = row.split('|');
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
    fn v2_summary_encodes_sizes_and_freed_bytes() {
        let cats = vec![
            DiskCleanupCategory {
                id: "user_temp".into(),
                label: "用户临时文件".into(),
                bytes: 1024 * 1024,
                requires_admin: false,
            },
            DiskCleanupCategory {
                id: "wu_cache".into(),
                label: "Windows 更新下载缓存".into(),
                bytes: 2 * 1024 * 1024,
                requires_admin: true,
            },
        ];
        let s = format_disk_cleanup_v2_summary(&cats, 512, "in_app_disk_cleanup");
        assert!(s.contains("categories=2"), "{s}");
        assert!(s.contains("total_bytes=3145728"), "{s}");
        assert!(s.contains("freed_bytes=512"), "{s}");
        assert!(s.contains("user_temp|用户临时文件|1048576|0"), "{s}");
        assert!(s.contains("wu_cache|Windows 更新下载缓存|2097152|1"), "{s}");
        let parsed = parse_disk_cleanup_categories(&s);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].0, "user_temp");
    }

    #[test]
    fn empty_categories() {
        let s = format_disk_cleanup_summary(&[]);
        assert!(s.contains("items=(none)"), "{s}");
        assert!(parse_disk_cleanup_categories(&s).is_empty());
    }
}
