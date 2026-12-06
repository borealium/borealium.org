use frosh::prelude::*;

use crate::components::Aside;
use crate::i18n::t;
use crate::markdown::{get_recent_posts, load_post};
use crate::state::AppState;

pub async fn get(mut ctx: Context<AppState>) -> RouteResult {
    let slug = ctx.param("slug").unwrap_or("").to_owned();
    if slug.is_empty() {
        return Err(HttpError::not_found("Blog post not found").into());
    }
    let Some(post) = load_post(&slug) else {
        return Err(HttpError::not_found(format!("Blog post not found: {slug}")).into());
    };
    let lang = ctx.state().lang.clone();
    ctx.state_mut().post = Some(post);
    ctx.state_mut().recent_posts = get_recent_posts(&lang, 3);
    ctx.page().await
}

pub async fn page(ctx: Context<AppState>) -> Element {
    let lang = ctx.state().lang.clone();
    let posts = ctx.state().recent_posts.clone();
    let Some(post) = ctx.state().post.clone() else {
        return rsx! { p { "Blog post not found" } };
    };

    let title = post.frontmatter.title.clone();
    let date = post.frontmatter.date.clone();
    let author = post.frontmatter.author.clone();
    let meta_desc: String = post.content.chars().take(160).collect();
    let news_label = t(&lang, "news", "News");

    rsx! {
        Head {
            title { "{title} | Borealium" }
            meta { name: "description", content: "{meta_desc}" }
        }
        article { class: "post",
            div { class: "content",
                header {
                    if !date.is_empty() {
                        div { class: "category-label",
                            time { "{date}" }
                        }
                    }
                    div { class: "divider" }
                    if let Some(auth) = author {
                        span { style: "font-size: 80%;", "Author: {auth}" }
                    }
                    h1 { "{title}" }
                }
                section { dangerous_inner_html: "{post.html}" }
            }
            Aside { category: news_label, posts, lang }
        }
    }
}
