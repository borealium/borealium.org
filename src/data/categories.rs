use std::collections::BTreeSet;

use crate::data::resources::get_all_resources;

pub const CATEGORIES_LIST: &[&str] = &[
    "package-management",
    "dictionaries",
    "grammar-checkers",
    "text-to-speech",
    "speech-recognition",
    "korp",
    "hyphenators",
    "mt",
    "langlearning",
    "wordinfl",
    "spellers",
    "keyboard-layouts",
    "speller-engines",
];

const HIDDEN_CATEGORIES: &[&str] = &["package-management", "speller-engines"];

pub fn get_all_categories() -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for &c in CATEGORIES_LIST {
        if seen.insert(c.to_owned()) {
            out.push(c.to_owned());
        }
    }
    for r in get_all_resources() {
        if !r.category.is_empty() && seen.insert(r.category.clone()) {
            out.push(r.category);
        }
    }
    out
}

pub fn get_ui_categories() -> Vec<String> {
    get_all_categories()
        .into_iter()
        .filter(|c| !HIDDEN_CATEGORIES.contains(&c.as_str()))
        .collect()
}
