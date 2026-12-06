use frosh::prelude::*;

use crate::components::Aside;
use crate::i18n::t;
use crate::markdown::{get_recent_posts, render_snippet_html};
use crate::search::perform_search;
use crate::state::AppState;

pub async fn get(mut ctx: Context<AppState>) -> RouteResult {
    let lang = ctx.state().lang.clone();
    let query = ctx.query_param("q").unwrap_or_default().trim().to_owned();
    let results = perform_search(&query, &lang, 30);
    ctx.state_mut().recent_posts = get_recent_posts(&lang, 3);
    ctx.state_mut().search_results = results;
    ctx.state_mut().search_query = query;
    ctx.page().await
}

pub async fn page(ctx: Context<AppState>) -> Element {
    let lang = ctx.state().lang.clone();
    let query = ctx.state().search_query.clone();
    let results = ctx.state().search_results.clone();
    let posts = ctx.state().recent_posts.clone();

    let search_results_label = t(&lang, "search-results", "Search results for");
    let search_label = t(&lang, "search", "Search");
    let no_results_label = t(&lang, "no-results", "No results found for");
    let instructions = t(
        &lang,
        "search-instructions",
        "Enter a search term above to find resources, languages, and categories.",
    );
    let news_label = t(&lang, "news", "News");

    let page_title = if !query.is_empty() {
        format!("{search_results_label} \"{query}\" | Borealium")
    } else {
        format!("{search_label} | Borealium")
    };

    rsx! {
        Head {
            title { "{page_title}" }
        }
        main { class: "search-page",
            div { class: "content",
                div { class: "title",
                    h1 {
                        if !query.is_empty() {
                            "{search_results_label} "
                            span { class: "search-query", "\"{query}\"" }
                        } else {
                            "{search_label}"
                        }
                    }
                }
                if !query.is_empty() && results.is_empty() {
                    p { style: "color: var(--color-text-secondary); padding: 32px 0;",
                        "{no_results_label} \"{query}\""
                    }
                }
                if query.is_empty() {
                    p { style: "color: var(--color-text-secondary); padding: 32px 0;",
                        "{instructions}"
                    }
                }
                ul { class: "search-page-results",
                    for result in &results {
                        {
                            let icon = match result.kind.as_str() {
                                "resource" => "tag-resource",
                                "category" => "tag-category",
                                "language" => "tag-language",
                                _ => "tag-page",
                            };
                            let key = format!("{}-{}", result.kind, result.id);
                            let desc_html = result.description.as_ref().map(|d| {
                                let clean = d.replace('\n', " ");
                                format!("{}...", render_snippet_html(&clean))
                            });
                            rsx! {
                                li { key: "{key}", class: "search-result",
                                    a { href: "{result.url}",
                                        img { src: "/static/images/{icon}.svg", alt: "" }
                                        span { "{result.title}" }
                                    }
                                    if let Some(html) = desc_html {
                                        div {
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
