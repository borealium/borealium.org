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
    let title = t_path(&lang, "about", "title", "About Borealium");
    let para1 = tmd_path(
        &lang,
        "about",
        "para1",
        "The Borealium web site is a central place to access language technology tools for the smaller languages of the Nordic countries.",
    );
    let para2 = tmd_path(
        &lang,
        "about",
        "para2",
        "The development of the site was financed by [Nordisk ministerråd](https://www.norden.org/en/nordic-council-ministers). The initiative to making the site was taken by [ASTIN](https://www.isof.se/vart-uppdrag/samarbeten/arbetsgruppen-for-sprakteknologi-i-norden-astin). Maintenance and administration is handled by [Divvun](https://divvun.no/en/index.html) and [Giellatekno](https://giellatekno.uit.no/index.eng.html) at [UiT The Arctic University of Norway](https://en.uit.no).",
    );
    let news_label = t(&lang, "news", "News");

    rsx! {
        Head {
            title { "{title} | Borealium" }
            meta { name: "description", content: "About the Borealium language technology portal" }
        }
        article { class: "post",
            div { class: "content",
                section {
                    h1 { "{title}" }
                    div { dangerous_inner_html: "{para1}" }
                    div { dangerous_inner_html: "{para2}" }
                }
            }
            Aside { category: news_label, posts, lang }
        }
    }
}
