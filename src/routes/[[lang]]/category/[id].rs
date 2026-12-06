use frosh::poem::http::StatusCode;
use frosh::prelude::*;

use crate::components::{Aside, CategoryLabel};
use crate::data::categories::get_all_categories;
use crate::data::resources::get_resources_by_category;
use crate::i18n::{select_locale, t, t_path};
use crate::markdown::{get_recent_posts, render_snippet_html};
use crate::state::AppState;

pub async fn get(mut ctx: Context<AppState>) -> RouteResult {
    let id = ctx.param("id").unwrap_or("").to_owned();
    let lang = ctx.state().lang.clone();

    if id == "voices" {
        return Ok(ctx.redirect(
            &format!("/{lang}/category/text-to-speech/"),
            StatusCode::MOVED_PERMANENTLY,
        ));
    }

    if !get_all_categories().iter().any(|c| c == &id) {
        return Err(HttpError::not_found(format!("Category \"{id}\" not found")).into());
    }

    ctx.state_mut().recent_posts = get_recent_posts(&lang, 3);
    ctx.page().await
}

pub async fn page(ctx: Context<AppState>) -> Element {
    let id = ctx.param("id").unwrap_or("").to_owned();
    let lang = ctx.state().lang.clone();
    let posts = ctx.state().recent_posts.clone();

    let category_name = t_path(&lang, "categories", &id, &id);
    let category_desc = t_path(
        &lang,
        "categories",
        &format!("{id}-description"),
        &format!("Resources in the {id} category"),
    );
    let cat_label = t(&lang, "category", "Category");
    let no_resources = t(
        &lang,
        "no-resources-in-category",
        "No resources were found in this category.",
    );
    let news_label = t(&lang, "news", "News");
    let resources = get_resources_by_category(&id);

    rsx! {
        Head {
            title { "{category_name} | Borealium" }
            meta { name: "description", content: "{category_desc}" }
        }
        div { class: "category-index",
            div { class: "content",
                div {
                    CategoryLabel { category: cat_label }
                    h1 { "{category_name}" }
                    p { "{category_desc}" }
                }
                ul { class: "search-page-results",
                    if resources.is_empty() {
                        div { "{no_resources}" }
                    }
                    for resource in &resources {
                        {
                            let name = select_locale(&lang, &resource.name).unwrap_or(&resource.id);
                            let desc_html = select_locale(&lang, &resource.description)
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
            Aside { category: news_label, posts, lang }
        }
    }
}
