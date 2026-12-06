use frosh::prelude::*;

use crate::components::Aside;
use crate::i18n::{t, t_path, tmd_path};
use crate::markdown::get_recent_posts;
use crate::state::AppState;

pub async fn get(mut ctx: Context<AppState>) -> RouteResult {
    let lang = ctx.state().lang.clone();
    ctx.state_mut().recent_posts = get_recent_posts(&lang, 3);
    ctx.page().await
}

pub async fn page(ctx: Context<AppState>) -> Element {
    let lang = ctx.state().lang.clone();
    let posts = ctx.state().recent_posts.clone();
    let title = t_path(&lang, "privacy", "title", "Privacy");
    let body = tmd_path(
        &lang,
        "privacy",
        "body",
        "The Borealium.org portal does not store any personally identifiable information, and uses only minimal analytics to be able to report site usage.\n\nPage analytics is done using [Plausible](https://plausible.io/), and is fully GDPR compliant.",
    );
    let news_label = t(&lang, "news", "News");

    rsx! {
        Head {
            title { "{title} | Borealium" }
            meta { name: "description", content: "Privacy policy for the Borealium language technology portal" }
        }
        article { class: "post",
            div { class: "content",
                section {
                    h1 { "{title}" }
                    div { dangerous_inner_html: "{body}" }
                }
            }
            Aside { category: news_label, posts, lang }
        }
    }
}
