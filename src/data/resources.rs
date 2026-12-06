use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::data::languages::languages_data;
use crate::data::pahkat::{PahkatPackage, PahkatRelease, get_cached_pahkat_repo};
use crate::i18n::{project_root, translate_for_path};
use crate::types::{Link, LinkType, Resource, ResourceRelease, ResourceType};

#[derive(Deserialize)]
struct RawLink {
    #[serde(rename = "type")]
    link_type: Option<LinkType>,
    url: String,
}

#[derive(Deserialize)]
struct RawResourceDescriptor {
    id: String,
    #[serde(rename = "resourceLang")]
    resource_lang: String,
    #[serde(default)]
    languages: Vec<String>,
    category: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(rename = "moreInfo", default)]
    more_info: bool,
    release: Option<ResourceRelease>,
    #[serde(rename = "documentationUrl")]
    documentation_url: Option<String>,
    #[serde(default)]
    links: Vec<RawLink>,
    #[serde(rename = "type")]
    resource_type: Option<ResourceType>,
}

#[derive(Deserialize)]
struct L10nConfig {
    #[serde(default)]
    paths: Vec<L10nPath>,
}

#[derive(Deserialize)]
struct L10nPath {
    #[serde(default)]
    locales: Vec<String>,
}

fn read_l10n_languages(root: &Path, resource_lang: &str) -> Vec<String> {
    let toml_path = root
        .join("resources")
        .join(format!("{resource_lang}-l10n.toml"));
    let mut locales = fs::read_to_string(&toml_path)
        .ok()
        .and_then(|s| toml::from_str::<L10nConfig>(&s).ok())
        .and_then(|cfg| cfg.paths.into_iter().next())
        .map(|p| p.locales)
        .unwrap_or_default();
    if !locales.iter().any(|l| l == "en") {
        locales.push("en".to_owned());
    }
    locales
}

fn make_resource_translations(
    key: &str,
    resource_lang: &str,
    languages: &[String],
) -> BTreeMap<String, String> {
    let path = format!("{resource_lang}-resources");
    let mut result = BTreeMap::new();
    for lang in languages {
        let translated = translate_for_path(lang, &path, key, None, Some(key));
        result.insert(lang.clone(), translated);
    }
    result
}

fn static_resources() -> &'static Vec<Resource> {
    static RESOURCES: OnceLock<Vec<Resource>> = OnceLock::new();
    RESOURCES.get_or_init(|| {
        let root = project_root();
        let json_path = root.join("data/resources.json");
        let raw = fs::read_to_string(&json_path).unwrap_or_else(|_| "[]".to_owned());
        let descriptors: Vec<RawResourceDescriptor> =
            serde_json::from_str(&raw).unwrap_or_default();

        let mut l10n_cache: BTreeMap<String, Vec<String>> = BTreeMap::new();
        descriptors
            .into_iter()
            .map(|d| {
                let langs = l10n_cache
                    .entry(d.resource_lang.clone())
                    .or_insert_with(|| read_l10n_languages(&root, &d.resource_lang))
                    .clone();
                let name = make_resource_translations(&d.id, &d.resource_lang, &langs);
                let description = make_resource_translations(
                    &format!("{}-description", d.id),
                    &d.resource_lang,
                    &langs,
                );
                let more_info = d.more_info.then(|| {
                    make_resource_translations(
                        &format!("{}-more-info", d.id),
                        &d.resource_lang,
                        &langs,
                    )
                });
                let links = d
                    .links
                    .into_iter()
                    .enumerate()
                    .map(|(idx, link)| Link {
                        link_type: link.link_type,
                        text: make_resource_translations(
                            &format!("{}-links-{idx}", d.id),
                            &d.resource_lang,
                            &langs,
                        ),
                        url: link.url,
                    })
                    .collect();

                Resource {
                    id: d.id,
                    resource_type: d.resource_type.unwrap_or(ResourceType::External),
                    category: d.category,
                    languages: d.languages,
                    tags: d.tags,
                    name,
                    description,
                    more_info,
                    release: d.release,
                    documentation_url: d.documentation_url,
                    links,
                }
            })
            .collect()
    })
}

fn find_stable_release(releases: &[PahkatRelease]) -> Option<(PahkatRelease, Vec<String>)> {
    let mut targets = BTreeSet::new();
    for rel in releases {
        for t in &rel.target {
            let label = match &t.arch {
                Some(arch) if !arch.is_empty() => format!("{}/{arch}", t.platform),
                _ => t.platform.clone(),
            };
            targets.insert(label);
        }
    }
    let stable = releases.iter().find(|r| r.channel.is_none())?.clone();
    Some((stable, targets.into_iter().collect()))
}

fn pahkat_package_to_resource(pkg: &PahkatPackage) -> Option<Resource> {
    let (stable, platforms) = find_stable_release(&pkg.release)?;
    let data = languages_data();
    let language_keys: Vec<&str> = data
        .languages
        .keys()
        .copied()
        .filter(|k| !data.ui_only.contains(k))
        .collect();

    let languages: Vec<String> = pkg
        .tags
        .iter()
        .filter(|t| t.starts_with("lang:") && t.as_str() != "lang:zxx")
        .map(|t| t.trim_start_matches("lang:").to_owned())
        .collect();

    if !languages.is_empty()
        && !languages
            .iter()
            .any(|l| language_keys.contains(&l.as_str()))
    {
        return None;
    }

    let category = pkg
        .tags
        .iter()
        .find(|t| t.starts_with("cat:"))
        .map(|t| t.trim_start_matches("cat:").to_owned())
        .unwrap_or_default();

    Some(Resource {
        id: pkg.id.clone(),
        resource_type: ResourceType::Pahkat,
        category,
        languages,
        tags: pkg.tags.clone(),
        name: pkg.name.clone(),
        description: pkg.description.clone(),
        more_info: None,
        release: Some(ResourceRelease {
            version: Some(stable.version),
            platforms,
            authors: if stable.authors.is_empty() {
                None
            } else {
                Some(stable.authors)
            },
            license: stable.license,
            license_url: stable.license_url,
        }),
        documentation_url: None,
        links: Vec::new(),
    })
}

fn get_pahkat_resources() -> Vec<Resource> {
    let Some(repo) = get_cached_pahkat_repo() else {
        return Vec::new();
    };
    repo.packages
        .iter()
        .filter(|pkg| !pkg.release.is_empty())
        .filter_map(pahkat_package_to_resource)
        .collect()
}

pub fn get_all_resources() -> Vec<Resource> {
    let mut all = static_resources().clone();
    all.extend(get_pahkat_resources());
    all
}

pub fn get_resource_by_id(id: &str) -> Option<Resource> {
    if let Some(res) = static_resources().iter().find(|r| r.id == id) {
        return Some(res.clone());
    }
    get_pahkat_resources().into_iter().find(|r| r.id == id)
}

pub fn get_resources_by_category(category: &str) -> Vec<Resource> {
    get_all_resources()
        .into_iter()
        .filter(|r| r.category == category)
        .collect()
}

pub fn get_resources_by_language(language: &str) -> Vec<Resource> {
    get_all_resources()
        .into_iter()
        .filter(|r| r.languages.iter().any(|l| l == language))
        .collect()
}
