use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

use crate::data::languages::languages_data;

type BundleTree = BTreeMap<String, BTreeMap<String, FluentBundle<Arc<FluentResource>>>>;

pub fn project_root() -> PathBuf {
    if let Ok(explicit) = std::env::var("BOREALIUM_ROOT")
        && !explicit.trim().is_empty()
    {
        return PathBuf::from(explicit);
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("locales").is_dir() && cwd.join("data").is_dir() {
        return cwd;
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn make_fallbacks(lang: &str) -> Vec<String> {
    if lang == "en" {
        return vec!["en".to_owned()];
    }
    let data = languages_data();
    if let Some((base, region)) = lang.split_once('-') {
        let regional_key = format!("{base}-{}", region.to_ascii_uppercase());
        if let Some(fb) = data.fallbacks.get(regional_key.as_str()) {
            let mut out = vec![lang.to_owned()];
            out.extend(fb.iter().map(|s| (*s).to_owned()));
            return out;
        }
        let mut out = vec![lang.to_owned(), base.to_owned()];
        if let Some(fb) = data.fallbacks.get(base) {
            out.extend(fb.iter().map(|s| (*s).to_owned()));
        } else {
            out.push("en".to_owned());
        }
        return out;
    }

    let mut out = vec![lang.to_owned()];
    if let Some(fb) = data.fallbacks.get(lang) {
        out.extend(fb.iter().map(|s| (*s).to_owned()));
    } else {
        out.push("en".to_owned());
    }
    out
}

fn collect_ftl_files(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<String>, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|e| e.path()).collect();
    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_ftl_files(root, &path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("ftl")
            && let Ok(rel) = path.strip_prefix(root)
        {
            let parts: Vec<String> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            if parts.len() < 2 {
                continue;
            }
            let lang = parts[0].clone();
            let filename = parts.last().cloned().unwrap_or_default();
            let stem = filename.trim_end_matches(".ftl");
            let mut chunks: Vec<String> = stem.split("_slash_").map(ToOwned::to_owned).collect();
            if let Some(last) = chunks.pop()
                && last != "index"
            {
                chunks.push(last);
            }
            out.push((lang, chunks, path));
        }
    }
}

fn load_bundle_tree() -> BundleTree {
    let root = project_root();
    let mut all_resources: BTreeMap<String, BTreeMap<String, Arc<FluentResource>>> =
        BTreeMap::new();

    for dir_name in ["locales", "resources"] {
        let dir = root.join(dir_name);
        if !dir.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        collect_ftl_files(&dir, &dir, &mut files);
        for (lang, chunks, file_path) in files {
            let Ok(content) = fs::read_to_string(&file_path) else {
                continue;
            };
            let resource = match FluentResource::try_new(content) {
                Ok(r) => Arc::new(r),
                Err((r, _errs)) => Arc::new(r),
            };
            let key = chunks.join("/");
            all_resources.entry(key).or_default().insert(lang, resource);
        }
    }

    let data = languages_data();
    let mut all_langs: Vec<String> = data.languages.keys().map(|s| (*s).to_owned()).collect();
    for (&lang, info) in &data.languages {
        for &region in info.regions {
            all_langs.push(format!("{lang}-{}", region.to_ascii_lowercase()));
        }
    }

    let mut tree: BundleTree = BTreeMap::new();
    for path_key in all_resources.keys() {
        let mut bundles = BTreeMap::new();
        for lang in &all_langs {
            let lang_id: LanguageIdentifier = lang
                .parse()
                .unwrap_or_else(|_| "en".parse().expect("valid en langid"));
            let mut bundle = FluentBundle::new_concurrent(vec![lang_id]);
            bundle.set_use_isolating(false);

            let fallbacks = make_fallbacks(lang);
            let mut chunks: Vec<&str> = if path_key.is_empty() {
                Vec::new()
            } else {
                path_key.split('/').collect()
            };

            while !chunks.is_empty() {
                let p = chunks.join("/");
                if let Some(res_map) = all_resources.get(&p) {
                    add_fallbacks_to_bundle(&mut bundle, res_map, &fallbacks);
                }
                chunks.pop();
            }
            if let Some(root_map) = all_resources.get("") {
                add_fallbacks_to_bundle(&mut bundle, root_map, &fallbacks);
            }

            bundles.insert(lang.clone(), bundle);
        }
        tree.insert(path_key.clone(), bundles);
    }

    tree
}

fn add_fallbacks_to_bundle(
    bundle: &mut FluentBundle<Arc<FluentResource>>,
    res_map: &BTreeMap<String, Arc<FluentResource>>,
    fallbacks: &[String],
) {
    for l in fallbacks {
        if let Some(r) = res_map.get(l) {
            let _ = bundle.add_resource(Arc::clone(r));
        }
        if let Some((base, region)) = l.split_once('-') {
            let upper = format!("{base}-{}", region.to_ascii_uppercase());
            if let Some(r) = res_map.get(&upper) {
                let _ = bundle.add_resource(Arc::clone(r));
            }
        }
    }
}

fn bundle_tree() -> &'static BundleTree {
    static TREE: OnceLock<BundleTree> = OnceLock::new();
    TREE.get_or_init(load_bundle_tree)
}

pub fn init_fluent() {
    let count = bundle_tree().len();
    tracing::info!("Loaded {count} Fluent bundle paths");
}

fn get_bundle<'a>(path: &str, lang: &str) -> Option<&'a FluentBundle<Arc<FluentResource>>> {
    let tree = bundle_tree();
    let fallbacks = make_fallbacks(lang);
    let mut chunks: Vec<&str> = if path.is_empty() {
        Vec::new()
    } else {
        path.split('/').collect()
    };

    while !chunks.is_empty() {
        let k = chunks.join("/");
        if let Some(lang_map) = tree.get(&k) {
            for l in &fallbacks {
                if let Some(b) = lang_map.get(l) {
                    return Some(b);
                }
            }
        }
        chunks.pop();
    }

    if let Some(root_map) = tree.get("") {
        for l in &fallbacks {
            if let Some(b) = root_map.get(l) {
                return Some(b);
            }
        }
    }
    None
}

pub fn translate_for_path(
    lang: &str,
    path: &str,
    key: &str,
    args: Option<&[(&str, &str)]>,
    fallback: Option<&str>,
) -> String {
    let Some(bundle) = get_bundle(path, lang) else {
        return fallback.unwrap_or(key).to_owned();
    };
    let Some(msg) = bundle.get_message(key) else {
        return fallback.unwrap_or(key).to_owned();
    };
    let Some(pattern) = msg.value() else {
        return fallback.unwrap_or(key).to_owned();
    };
    let mut errors = Vec::new();
    let formatted = if let Some(pairs) = args {
        let mut fargs = FluentArgs::new();
        for &(k, v) in pairs {
            fargs.set(k, FluentValue::from(v));
        }
        bundle.format_pattern(pattern, Some(&fargs), &mut errors)
    } else {
        bundle.format_pattern(pattern, None, &mut errors)
    };
    if !errors.is_empty() {
        return fallback.unwrap_or(key).to_owned();
    }
    formatted.into_owned()
}

pub fn t(lang: &str, key: &str, fallback: &str) -> String {
    translate_for_path(lang, "", key, None, Some(fallback))
}

pub fn t_args(lang: &str, key: &str, args: &[(&str, &str)], fallback: &str) -> String {
    translate_for_path(lang, "", key, Some(args), Some(fallback))
}

pub fn t_path(lang: &str, path: &str, key: &str, fallback: &str) -> String {
    translate_for_path(lang, path, key, None, Some(fallback))
}

pub fn tmd_path(lang: &str, path: &str, key: &str, fallback: &str) -> String {
    let text = t_path(lang, path, key, fallback);
    crate::markdown::render_snippet_html(&text)
}

pub fn autonym(tag: &str) -> String {
    let base = tag.split('-').next().unwrap_or(tag);
    languages_data()
        .languages
        .get(base)
        .map(|l| l.autonym.to_owned())
        .unwrap_or_else(|| tag.to_owned())
}

pub fn fallback_locales(lang_id: &str) -> Vec<String> {
    let data = languages_data();
    if let Some((base, region)) = lang_id.split_once('-') {
        let regional_key = format!("{base}-{}", region.to_ascii_uppercase());
        if let Some(fb) = data.fallbacks.get(regional_key.as_str()) {
            return fb.iter().map(|s| (*s).to_owned()).collect();
        }
        if let Some(fb) = data.fallbacks.get(base) {
            return fb.iter().map(|s| (*s).to_owned()).collect();
        }
        return vec!["en".to_owned()];
    }
    data.fallbacks
        .get(lang_id)
        .map(|fb| fb.iter().map(|s| (*s).to_owned()).collect())
        .unwrap_or_else(|| vec!["en".to_owned()])
}

pub fn select_locale<'a>(lang_id: &str, input: &'a BTreeMap<String, String>) -> Option<&'a str> {
    if let Some(v) = input.get(lang_id) {
        return Some(v.as_str());
    }
    for fb in fallback_locales(lang_id) {
        if let Some(v) = input.get(&fb) {
            return Some(v.as_str());
        }
    }
    input.get("en").map(String::as_str)
}

pub fn get_website_languages() -> &'static [&'static str] {
    languages_data().website_languages
}

pub fn is_valid_language(lang: &str) -> bool {
    let data = languages_data();
    if data.website_languages.contains(&lang) {
        return true;
    }
    if let Some((base, region)) = lang.split_once('-')
        && data.website_languages.contains(&base)
        && let Some(info) = data.languages.get(base)
    {
        let upper = region.to_ascii_uppercase();
        return info.regions.contains(&upper.as_str());
    }
    false
}

pub fn get_default_language() -> &'static str {
    "nb"
}

pub fn parse_accept_language(header: Option<&str>) -> String {
    let Some(header) = header else {
        return get_default_language().to_owned();
    };
    let data = languages_data();
    let website_langs: BTreeSet<&str> = data.website_languages.iter().copied().collect();

    let mut parsed: Vec<(String, Option<String>, f32)> = header
        .split(',')
        .filter_map(|part| {
            let trimmed = part.trim();
            if trimmed.is_empty() {
                return None;
            }
            let mut split = trimmed.split(';');
            let full_tag = split.next()?.trim().to_ascii_lowercase();
            let q = split
                .next()
                .and_then(|qp| qp.split('=').nth(1))
                .and_then(|v| v.trim().parse::<f32>().ok())
                .unwrap_or(1.0);
            let mut tag_parts = full_tag.split('-');
            let lang = tag_parts.next()?.to_owned();
            let region = tag_parts.next().map(|r| r.to_ascii_uppercase());
            Some((lang, region, q))
        })
        .collect();
    parsed.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));

    let base_langs: BTreeSet<&str> = parsed.iter().map(|(l, _, _)| l.as_str()).collect();
    let inferred_region =
        if base_langs.contains("nn") || base_langs.contains("no") || base_langs.contains("nb") {
            Some("NO")
        } else if base_langs.contains("sv") || base_langs.contains("fi") {
            Some("SE")
        } else {
            None
        };

    for (lang, region, _) in &parsed {
        if let Some(reg) = region
            && let Some(info) = data.languages.get(lang.as_str())
            && info.regions.contains(&reg.as_str())
        {
            return format!("{lang}-{}", reg.to_ascii_lowercase());
        }
        if website_langs.contains(lang.as_str()) {
            if let Some(inf) = inferred_region
                && let Some(info) = data.languages.get(lang.as_str())
                && info.regions.contains(&inf)
            {
                return format!("{lang}-{}", inf.to_ascii_lowercase());
            }
            return lang.clone();
        }
    }

    get_default_language().to_owned()
}

pub fn get_language_title(lang_tag: &str, ui_lang: &str) -> String {
    let fallback = autonym(lang_tag);
    t_path(ui_lang, "languages", lang_tag, &fallback)
}

pub fn strip_lang_prefix(pathname: &str) -> String {
    let trimmed = pathname.trim_start_matches('/');
    let mut parts = trimmed.splitn(2, '/');
    let first = parts.next().unwrap_or("");
    let rest = parts.next().unwrap_or("");
    let raw = if !first.is_empty() && is_valid_language(first) {
        if rest.is_empty() {
            "/".to_owned()
        } else {
            format!("/{rest}")
        }
    } else if pathname.is_empty() {
        "/".to_owned()
    } else {
        pathname.to_owned()
    };
    if raw.ends_with('/') {
        raw
    } else {
        format!("{raw}/")
    }
}
