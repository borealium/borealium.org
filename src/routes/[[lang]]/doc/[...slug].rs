use frosh::prelude::*;

use crate::i18n::t;
use crate::markdown::load_doc;
use crate::state::AppState;

pub async fn get(mut ctx: Context<AppState>) -> RouteResult {
    let slug = ctx.param("slug").unwrap_or("").to_owned();
    if slug.is_empty() {
        return Err(HttpError::not_found("Documentation page not found").into());
    }
    let Some(doc) = load_doc(&slug) else {
        return Err(HttpError::not_found(format!("Documentation not found: {slug}")).into());
    };
    ctx.state_mut().doc = Some(doc);
    ctx.page().await
}

#[component]
fn TocList(entries: Vec<TocEntry>) -> Element {
    if entries.is_empty() {
        return rsx! {};
    }
    rsx! {
        ol {
            for entry in entries {
                li { key: "{entry.id}",
                    a { href: "#{entry.id}", "{entry.text}" }
                    if !entry.children.is_empty() {
                        TocList { entries: entry.children }
                    }
                }
            }
        }
    }
}

pub async fn page(ctx: Context<AppState>) -> Element {
    let lang = ctx.state().lang.clone();
    let Some(doc) = ctx.state().doc.clone() else {
        return rsx! { p { "Documentation not found" } };
    };

    let title = doc
        .frontmatter
        .title
        .clone()
        .or_else(|| doc.toc.first().map(|e| e.text.clone()))
        .unwrap_or_else(|| "Documentation".to_owned());
    let back_to_top = t(&lang, "back-to-top", "Back to top");

    rsx! {
        Head {
            title { "{title} | Borealium" }
            meta { name: "description", content: "{title} - Borealium Documentation" }
        }
        article { class: "doc",
            nav { class: "toc",
                TocList { entries: doc.toc }
                div { style: "height: 64px;" }
                a { href: "#top", class: "back-to-top", "↑ {back_to_top}" }
            }
            div { class: "content",
                section {
                    "data-toc-context": "true",
                    dangerous_inner_html: "{doc.html}",
                }
            }
        }
    }
}
