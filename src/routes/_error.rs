use frosh::poem::{Error, Response};
use frosh::prelude::*;

use crate::i18n::t;
use crate::state::AppState;

pub async fn error(ctx: Context<AppState>, err: Error) -> Response {
    let lang = if ctx.state().lang.is_empty() {
        "en".to_owned()
    } else {
        ctx.state().lang.clone()
    };
    let status = err.status().as_u16();
    let message = if status == 404 {
        t(&lang, "error-404-message", "Page not found")
    } else if status == 500 {
        t(&lang, "error-500-message", "Internal server error")
    } else {
        err.to_string()
    };
    let title = if status == 404 {
        t(&lang, "error-404-title", "404 - Not Found")
    } else {
        t(&lang, "error-title", &format!("Error {status}"))
    };
    let suggestion = t(
        &lang,
        "error-404-suggestion",
        "The page you're looking for doesn't exist or has been moved.",
    );
    let go_home = t(&lang, "error-go-home", "Go to homepage");

    ctx.render_error(
        &err,
        rsx! {
            Head {
                title { "{title} | Borealium" }
            }
            div { class: "error-page",
                div { class: "error-content",
                    h1 { class: "error-code", "{status}" }
                    p { class: "error-message", "{message}" }
                    if status == 404 {
                        p { class: "error-suggestion", "{suggestion}" }
                    }
                    a { href: "/{lang}/", class: "error-home-link", "{go_home}" }
                }
            }
        },
    )
}
