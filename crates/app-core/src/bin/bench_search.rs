
use new_settings_catalog::SettingsCatalog;
use new_settings_search_engine::{SearchEngine, SearchQuery};
use new_settings_domain::AppMode;
use std::time::Instant;

fn main() {
    let catalog = SettingsCatalog::new();
    println!("catalog_items={}", catalog.all().len());
    let summaries = catalog.category_summaries();
    for s in &summaries {
        println!(
            "cat={} total={} native={} managed={} uri={} ro={} planned={} unsupported={}",
            s.id, s.total_count, s.native_count, s.managed_count, s.uri_count, s.read_only_count, s.planned_count, s.unsupported_count
        );
    }

    let queries = [
        "深色模式",
        "rwldq",
        "改 DNS",
        "合盖不休眠",
        "暂停更新",
        "永久暂停",
        "设备管理器",
        "BitLocker",
        "yyssms",
        "bluetooth",
    ];

    // warmup
    for _ in 0..20 {
        let _ = SearchEngine::search(&catalog, &SearchQuery {
            text: "theme".into(),
            category: None,
            status: None,
            max_risk: None,
            mode: AppMode::Standard,
            limit: Some(20),
        });
    }

    for q in queries {
        let mut total_us = 0u128;
        let mut hits = 0usize;
        let rounds = 200;
        for _ in 0..rounds {
            let start = Instant::now();
            let res = SearchEngine::search(&catalog, &SearchQuery {
                text: q.into(),
                category: None,
                status: None,
                max_risk: None,
                mode: AppMode::Advanced,
                limit: Some(20),
            });
            total_us += start.elapsed().as_micros();
            hits = res.total_matched;
        }
        let avg = total_us as f64 / rounds as f64;
        println!("query={:?} hits={} avg_us={:.2} avg_ms={:.4}", q, hits, avg, avg / 1000.0);
    }
}
