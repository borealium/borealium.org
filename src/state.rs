use crate::data::keyboard::KeyboardPageData;
use crate::markdown::{ParsedDoc, ParsedPost};
use crate::types::{Resource, SearchResult, SimplePost};

#[derive(Clone, Debug, Default)]
pub struct PageMeta {
    pub title: Option<String>,
    pub description: Option<String>,
    pub image: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AppState {
    pub lang: String,
    pub resource: Option<Resource>,
    pub keyboard: Option<KeyboardPageData>,
    pub doc: Option<ParsedDoc>,
    pub post: Option<ParsedPost>,
    pub recent_posts: Vec<SimplePost>,
    pub search_results: Vec<SearchResult>,
    pub search_query: String,
    pub meta: PageMeta,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            lang: "en".to_owned(),
            resource: None,
            keyboard: None,
            doc: None,
            post: None,
            recent_posts: Vec::new(),
            search_results: Vec::new(),
            search_query: String::new(),
            meta: PageMeta::default(),
        }
    }
}
