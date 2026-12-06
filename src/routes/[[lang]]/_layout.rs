use frosh::prelude::*;

use crate::components::{Footer, Navbar};
use crate::state::AppState;

pub fn layout(ctx: &Context<AppState>, children: Element) -> Element {
    let lang = if ctx.state().lang.is_empty() {
        "en".to_owned()
    } else {
        ctx.state().lang.clone()
    };
    let url = ctx.url().path().to_owned();
    let search_query = ctx.query_param("q").unwrap_or_default();

    rsx! {
        div { class: "wrapper",
            Navbar { lang: lang.clone(), url, search_query }
            div { class: "navbar-offset-wrapper",
                {children}
            }
            Footer { lang }
        }
    }
}
