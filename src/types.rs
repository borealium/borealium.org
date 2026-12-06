use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub type LangTag = String;
pub type CategoryId = String;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LinkType {
    Normal,
    AppleAppStore,
    GooglePlayStore,
    #[serde(rename = "macos")]
    MacOs,
    Windows,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResourceType {
    External,
    Pahkat,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    #[serde(rename = "type")]
    pub link_type: Option<LinkType>,
    pub text: BTreeMap<LangTag, String>,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceRelease {
    pub version: Option<String>,
    pub platforms: Vec<String>,
    pub authors: Option<Vec<String>>,
    pub license: Option<String>,
    #[serde(rename = "licenseUrl")]
    pub license_url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TtsVoice {
    pub language: LangTag,
    pub name: String,
    pub gender: String,
    #[serde(rename = "apiUrl")]
    pub api_url: String,
    #[serde(rename = "sampleText")]
    pub sample_text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resource {
    pub id: String,
    #[serde(rename = "type")]
    pub resource_type: ResourceType,
    pub category: CategoryId,
    pub languages: Vec<LangTag>,
    pub tags: Vec<String>,
    pub name: BTreeMap<LangTag, String>,
    pub description: BTreeMap<LangTag, String>,
    pub more_info: Option<BTreeMap<LangTag, String>>,
    pub release: Option<ResourceRelease>,
    pub documentation_url: Option<String>,
    pub links: Vec<Link>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LanguageNode {
    pub autonym: String,
    pub title: String,
    pub code: String,
    pub coordinates: [f64; 2],
    #[serde(rename = "labelPosition")]
    pub label_position: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SearchResult {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub url: String,
    pub score: f64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimplePost {
    pub id: String,
    pub date: String,
    pub tag: String,
    pub title: String,
    pub url: String,
    pub excerpt: Option<String>,
}
