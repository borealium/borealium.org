use frosh::prelude::*;

use crate::components::{Aside, MainBlock, SecondaryBlock1, SecondaryBlock2};
use crate::i18n::t;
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
    let site_title = t(
        &lang,
        "site-title",
        "Borealium - Language Technology Resources",
    );
    let site_desc = t(
        &lang,
        "site-description",
        "Language technology tools and resources for Nordic and minority languages",
    );
    let news_label = t(&lang, "news", "News");

    rsx! {
        Head {
            title { "{site_title}" }
            meta { name: "description", content: "{site_desc}" }
        }
        main { class: "landing",
            div { class: "blocks",
                div { class: "big-block",
                    MainBlock { lang: lang.clone() }
                }
                div { class: "small-block",
                    SecondaryBlock1 { lang: lang.clone() }
                }
                div { class: "small-block",
                    SecondaryBlock2 { lang: lang.clone() }
                }
            }
            Aside { category: news_label, posts, lang }
        }
    }
}
