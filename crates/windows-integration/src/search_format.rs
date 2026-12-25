//! Pure helpers for Windows Search crawl scope URLs (no Windows APIs).

use new_settings_domain::DomainError;

/// Normalize a filesystem path into a Windows Search file:/// crawl URL.
pub fn search_scope_url_from_path(path: &str) -> Result<String, DomainError> {
    let p = path.trim().trim_matches('"');
    if p.is_empty() {
        return Err(DomainError::ValidationFailed("索引路径不能为空".into()));
    }
    if p.len() > 240 {
        return Err(DomainError::ValidationFailed("索引路径过长".into()));
    }
    if p.chars().any(|c| matches!(c, '<' | '>' | '|' | '\n' | '\r' | '\0')) {
        return Err(DomainError::ValidationFailed("索引路径含非法字符".into()));
    }
    let mut normalized = p.replace('/', "\\");
    if !normalized.ends_with('\\') {
        normalized.push('\\');
    }
    Ok(format!("file:///{normalized}"))
}

/// Parse included=/excluded= pipe lists from a search_index summary.
pub fn parse_search_index_lists(summary: &str) -> (Vec<String>, Vec<String>) {
    fn take_field<'a>(blob: &'a str, key: &str) -> Option<&'a str> {
        let needle = format!("{key}=");
        let idx = blob.find(&needle)?;
        let after = &blob[idx + needle.len()..];
        let mut ends = Vec::new();
        for sep in [" ;", "; ", " included=", " excluded=", " service=", " note="] {
            if let Some(i) = after.find(sep) {
                ends.push(i);
            }
        }
        // Also stop at a bare " excluded=" / " included=" without relying only on leading space.
        for sep in ["excluded=", "included="] {
            // skip the field we are currently reading if needle starts with it
            if let Some(i) = after.find(sep) {
                // ignore match at 0 (would be weird); keep later field starts
                if i > 0 {
                    ends.push(i.saturating_sub(1)); // include preceding space when present
                }
            }
        }
        let end = ends.into_iter().min().unwrap_or(after.len());
        Some(after[..end].trim().trim_matches(';'))
    }
    fn split_list(val: &str) -> Vec<String> {
        if val.is_empty() || val == "(none)" {
            return Vec::new();
        }
        val.split("||")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
    (
        split_list(take_field(summary, "included").unwrap_or("")),
        split_list(take_field(summary, "excluded").unwrap_or("")),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_url_normalizes_slash_and_trailing() {
        let u = search_scope_url_from_path("C:/Users/Public").unwrap();
        assert_eq!(u, "file:///C:\\Users\\Public\\");
    }

    #[test]
    fn scope_url_rejects_empty_and_bad_chars() {
        assert!(search_scope_url_from_path("").is_err());
        assert!(search_scope_url_from_path("C:\\a|b").is_err());
    }

    #[test]
    fn parse_lists_from_summary() {
        let s = "search_index: service=running included=/Users||/Data excluded=/Temp ; note=x";
        let (inc, exc) = parse_search_index_lists(s);
        assert_eq!(inc, vec!["/Users", "/Data"]);
        assert_eq!(exc, vec!["/Temp"]);
    }
}
