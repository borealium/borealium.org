use unicode_normalization::UnicodeNormalization;

use crate::data::categories::get_all_categories;
use crate::data::languages::languages_data;
use crate::data::resources::get_all_resources;
use crate::i18n::{select_locale, t_path};
use crate::types::SearchResult;

fn normalize(input: &str) -> String {
    input
        .to_lowercase()
        .nfd()
        .filter(|ch| !('\u{0300}'..='\u{036f}').contains(ch))
        .collect()
}

fn search_score(query: &str, text: &str) -> f64 {
    let nq = normalize(query);
    let nt = normalize(text);
    if nq.is_empty() || nt.is_empty() {
        return 0.0;
    }
    if nt == nq {
        return 100.0;
    }
    if nt.starts_with(&nq) {
        return 80.0;
    }
    if nt.contains(&format!(" {nq} "))
        || nt.starts_with(&format!("{nq} "))
        || nt.ends_with(&format!(" {nq}"))
    {
        return 60.0;
    }
    if nt.contains(&nq) {
        return 40.0;
    }
    0.0
}

pub fn perform_search(query: &str, lang: &str, limit: usize) -> Vec<SearchResult> {
    let q = query.trim();
    if q.chars().count() < 2 {
        return Vec::new();
    }

    let mut results = Vec::new();

    for resource in get_all_resources() {
        let name = select_locale(lang, &resource.name)
            .or_else(|| resource.name.get("en").map(String::as_str))
            .unwrap_or(&resource.id);
        let desc = select_locale(lang, &resource.description)
            .or_else(|| resource.description.get("en").map(String::as_str))
            .unwrap_or("");
        let name_score = search_score(q, name);
        let en_name_score = resource
            .name
            .get("en")
            .map(|n| search_score(q, n))
            .unwrap_or(0.0);
        let desc_score = search_score(q, desc) * 0.5;
        let id_score = search_score(q, &resource.id) * 0.3;
        let score = name_score.max(en_name_score).max(desc_score).max(id_score);

        if score > 0.0 {
            let short_desc: Option<String> = if desc.is_empty() {
                None
            } else {
                Some(desc.chars().take(150).collect())
            };
            results.push(SearchResult {
                kind: "resource".to_owned(),
                id: resource.id.clone(),
                title: name.to_owned(),
                description: short_desc,
                url: format!("/{lang}/resource/{}/", resource.id),
                score,
            });
        }
    }

    let langs = languages_data();
    for (&tag, info) in &langs.languages {
        if langs.hidden.contains(&tag) || langs.ui_only.contains(&tag) {
            continue;
        }
        let localized = t_path(lang, "languages", tag, info.autonym);
        let autonym_score = search_score(q, info.autonym);
        let local_score = search_score(q, &localized);
        let tag_score = search_score(q, tag) * 0.8;
        let score = autonym_score.max(local_score).max(tag_score);
        if score > 0.0 {
            results.push(SearchResult {
                kind: "language".to_owned(),
                id: tag.to_owned(),
                title: info.autonym.to_owned(),
                description: None,
                url: format!("/{lang}/language/{tag}/"),
                score,
            });
        }
    }

    for cat_id in get_all_categories() {
        let title = t_path(lang, "categories", &cat_id, &cat_id);
        let score = search_score(q, &title).max(search_score(q, &cat_id));
        if score > 0.0 {
            results.push(SearchResult {
                kind: "category".to_owned(),
                id: cat_id.clone(),
                title,
                description: None,
                url: format!("/{lang}/category/{cat_id}/"),
                score,
            });
        }
    }

    results.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.title.cmp(&b.title))
    });
    results.truncate(limit);
    results
}
