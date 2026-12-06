use std::collections::BTreeMap;

use frosh::prelude::*;

use crate::components::CategoryLabel;
use crate::data::languages::languages_data;
use crate::data::resources::get_resources_by_language;
use crate::i18n::{autonym, select_locale, t, t_path};
use crate::markdown::render_snippet_html;
use crate::state::AppState;
use crate::types::Resource;

pub async fn get(ctx: Context<AppState>) -> RouteResult {
    let tag = ctx.param("tag").unwrap_or("");
    if !languages_data().languages.contains_key(tag) {
        return Err(HttpError::not_found(format!("Language \"{tag}\" not found")).into());
    }
    ctx.page().await
}

pub async fn page(ctx: Context<AppState>) -> Element {
    let tag = ctx.param("tag").unwrap_or("").to_owned();
    let lang = ctx.state().lang.clone();

    let fallback_name = autonym(&tag);
    let language_name = t_path(&lang, "languages", &tag, &fallback_name);
    let desc_key = format!("{tag}-description");
    let language_desc = t_path(&lang, "languages", &desc_key, "");
    let lang_label = t(&lang, "language", "Language");
    let no_resources = t(
        &lang,
        "no-resources-in-category",
        "No resources were found for this language.",
    );

    let resources = get_resources_by_language(&tag);
    let mut grouped: BTreeMap<String, Vec<Resource>> = BTreeMap::new();
    for res in &resources {
        grouped
            .entry(res.category.clone())
            .or_default()
            .push(res.clone());
    }

    rsx! {
        Head {
            title { "{language_name} | Borealium" }
            meta {
                name: "description",
                content: "Language technology resources for {language_name}",
            }
        }
        div { class: "category-index",
            div { class: "content",
                div {
                    CategoryLabel { category: lang_label }
                    h1 { title: "{language_name}", "{language_name}" }
                    if !language_desc.is_empty() && language_desc != desc_key {
                        p { "{language_desc}" }
                    }
                }
                div { class: "search-page-results",
                    if resources.is_empty() {
                        div { "{no_resources}" }
                    }
                    for (category, cat_resources) in &grouped {
                        {
                            let cat_title = t_path(&lang, "categories", category, category);
                            rsx! {
                                div { key: "{category}", class: "category",
                                    a {
                                        class: "tag tag-category",
                                        href: "/{lang}/category/{category}/",
                                        "{cat_title}"
                                    }
                                    ul {
                                        for resource in cat_resources {
                                            {
                                                let name = select_locale(&lang, &resource.name)
                                                    .unwrap_or(&resource.id);
                                                let desc_html =
                                                    select_locale(&lang, &resource.description)
                                                        .map(render_snippet_html);
                                                rsx! {
                                                    li { key: "{resource.id}", class: "search-result",
                                                        a { href: "/{lang}/resource/{resource.id}/",
                                                            img { src: "/static/images/tag-resource.svg", alt: "" }
                                                            strong { "{name}" }
                                                        }
                                                        if let Some(html) = desc_html {
                                                            p {
                                                                class: "description",
                                                                dangerous_inner_html: "{html}",
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
