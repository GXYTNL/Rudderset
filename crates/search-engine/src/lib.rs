pub mod fuzzy;
pub mod natural_language;

use new_settings_catalog::SettingsCatalog;
use new_settings_domain::{
    AppMode, ImplementationStatus, RiskLevel, SettingCategory, SettingItem, SettingValue,
};
use serde::{Deserialize, Serialize};
use std::time::Instant;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SearchQuery {
    pub text: String,
    pub category: Option<SettingCategory>,
    pub status: Option<ImplementationStatus>,
    pub max_risk: Option<RiskLevel>,
    pub mode: AppMode,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub item: SettingItem,
    pub score: u32,
    pub matched_by: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_value: Option<SettingValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_source_hint_zh: Option<String>,
    #[serde(default)]
    pub requires_restart: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    pub query: String,
    pub hits: Vec<SearchHit>,
    pub total_matched: usize,
    pub elapsed_us: u128,
}

pub struct SearchEngine;

impl SearchEngine {
    pub fn search(catalog: &SettingsCatalog, query: &SearchQuery) -> SearchResponse {
        let start = Instant::now();
        let raw_q = query.text.trim();
        let q_lower = raw_q.to_lowercase();
        let expanded_terms = natural_language::expand_intent_terms(&q_lower);

        let mut hits: Vec<SearchHit> = catalog
            .all()
            .iter()
            .filter(|item| {
                if query.mode == AppMode::Standard && item.advanced_only {
                    return false;
                }
                if let Some(cat) = query.category {
                    if item.category != cat {
                        return false;
                    }
                }
                if let Some(st) = query.status {
                    if item.status != st {
                        return false;
                    }
                }
                if let Some(max_r) = query.max_risk {
                    if item.risk_level > max_r {
                        return false;
                    }
                }
                true
            })
            .filter_map(|item| {
                if q_lower.is_empty() {
                    return Some(SearchHit {
                        item: item.clone(),
                        score: 100,
                        matched_by: vec!["browse".to_string()],
                        current_value: None,
                        value_source_hint_zh: None,
                        requires_restart: false,
                    });
                }

                let (score, reasons) = score_item(item, &q_lower, &expanded_terms);
                if score > 0 {
                    Some(SearchHit {
                        item: item.clone(),
                        score,
                        matched_by: reasons,
                        current_value: None,
                        value_source_hint_zh: item.value_source_hint_zh.clone(),
                        requires_restart: item.requires_restart,
                    })
                } else {
                    None
                }
            })
            .collect();

        hits.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then_with(|| a.item.title_zh.cmp(&b.item.title_zh))
        });

        let total_matched = hits.len();
        if let Some(limit) = query.limit {
            hits.truncate(limit);
        }

        SearchResponse {
            query: raw_q.to_string(),
            hits,
            total_matched,
            elapsed_us: start.elapsed().as_micros(),
        }
    }
}

fn score_item(item: &SettingItem, q: &str, expanded: &[String]) -> (u32, Vec<String>) {
    let mut score: u32 = 0;
    let mut reasons = Vec::new();

    let title_zh = item.title_zh.to_lowercase();
    let title_en = item.title_en.to_lowercase();
    let desc_zh = item.description_zh.to_lowercase();
    let pinyin = item.pinyin.to_lowercase();
    let pinyin_compact = pinyin.replace(' ', "");
    let initials = item.pinyin_initials.to_lowercase();
    let cat_zh = item.category.title_zh().to_lowercase();
    let cat_en = item.category.title_en().to_lowercase();
    let sub_zh = item.subcategory_zh.to_lowercase();

    if title_zh == q || title_en == q {
        score += 120;
        reasons.push("title_exact".to_string());
    } else if title_zh.contains(q) || title_en.contains(q) {
        score += 90;
        reasons.push("title_contains".to_string());
    }

    for alias in &item.aliases {
        let al = alias.to_lowercase();
        if al == q {
            score += 105;
            reasons.push("alias_exact".to_string());
            break;
        } else if al.contains(q) || (q.contains(&al) && al.chars().count() >= 2) {
            score += 80;
            reasons.push("alias_match".to_string());
            break;
        }
    }

    if q.is_ascii() {
        let q_compact = q.replace(' ', "");
        if initials == q_compact {
            score += 95;
            reasons.push("pinyin_initials_exact".to_string());
        } else if initials.starts_with(&q_compact) || initials.contains(&q_compact) {
            score += 75;
            reasons.push("pinyin_initials".to_string());
        }

        if pinyin_compact.contains(&q_compact) || pinyin.contains(q) {
            score += 85;
            reasons.push("pinyin_full".to_string());
        }
    }

    if cat_zh.contains(q) || cat_en.contains(q) || sub_zh.contains(q) {
        score += 45;
        reasons.push("category".to_string());
    }
    if desc_zh.contains(q) {
        score += 40;
        reasons.push("description".to_string());
    }
    if item.id.to_lowercase().contains(q) || item.tags.iter().any(|t| t.to_lowercase().contains(q)) {
        score += 35;
        reasons.push("tag_or_id".to_string());
    }

    if score == 0 {
        for term in expanded {
            if title_zh.contains(term)
                || desc_zh.contains(term)
                || item.aliases.iter().any(|a| a.to_lowercase().contains(term))
                || item.tags.iter().any(|t| t.to_lowercase().contains(term))
            {
                score += 65;
                reasons.push(format!("intent:{}", term));
                break;
            }
        }
    }

    if score == 0 && q.chars().count() >= 4 {
        if fuzzy::is_subsequence(q, &title_en) || fuzzy::is_subsequence(q, &pinyin_compact) {
            score += 35;
            reasons.push("fuzzy_subsequence".to_string());
        } else if q.is_ascii() && q.len() >= 4 {
            let candidates = [title_en.as_str(), pinyin_compact.as_str()];
            for cand in candidates {
                for word in cand.split(|c: char| !c.is_alphanumeric()) {
                    if word.len() >= 4 && fuzzy::levenshtein(q, word) <= 2 {
                        score += 30;
                        reasons.push("fuzzy_typo".to_string());
                        break;
                    }
                }
            }
        }
    }

    if score > 0 && matches!(item.status, ImplementationStatus::Native | ImplementationStatus::AppPreference | ImplementationStatus::Managed) {
        score += 5;
    }

    (score, reasons)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_chinese_english_pinyin_initials_and_intent() {
        let catalog = SettingsCatalog::new();

        let res = SearchEngine::search(&catalog, &SearchQuery { text: "深色模式".into(), mode: AppMode::Advanced, ..Default::default() });
        assert!(!res.hits.is_empty());
        assert_eq!(res.hits[0].item.id, "personalization.app_theme");

        let res = SearchEngine::search(&catalog, &SearchQuery { text: "rwldq".into(), mode: AppMode::Standard, ..Default::default() });
        assert!(!res.hits.is_empty());
        assert_eq!(res.hits[0].item.id, "personalization.taskbar_alignment");

        let res = SearchEngine::search(&catalog, &SearchQuery { text: "jiantieban".into(), mode: AppMode::Standard, ..Default::default() });
        assert!(!res.hits.is_empty());
        assert_eq!(res.hits[0].item.id, "system.clipboard_history");

        let res = SearchEngine::search(&catalog, &SearchQuery { text: "屏幕太亮了想护眼".into(), mode: AppMode::Standard, ..Default::default() });
        assert!(!res.hits.is_empty());
        assert!(res.hits.iter().any(|h| h.item.id == "personalization.app_theme"));

        let res = SearchEngine::search(&catalog, &SearchQuery { text: "clipbord".into(), mode: AppMode::Standard, ..Default::default() });
        assert!(!res.hits.is_empty());
        assert!(res.hits.iter().any(|h| h.item.id == "system.clipboard_history"));

        let std_res = SearchEngine::search(&catalog, &SearchQuery { text: "UAC".into(), mode: AppMode::Standard, ..Default::default() });
        assert!(std_res.hits.is_empty());
        let adv_res = SearchEngine::search(&catalog, &SearchQuery { text: "UAC".into(), mode: AppMode::Advanced, ..Default::default() });
        assert!(!adv_res.hits.is_empty());
    }
}
