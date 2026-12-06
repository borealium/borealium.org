use frosh::poem::http::{StatusCode, header};
use frosh::prelude::*;

use crate::i18n::{init_fluent, is_valid_language, parse_accept_language};
use crate::state::AppState;

pub fn middleware() -> SharedMiddleware<AppState> {
    middleware_fn(|mut ctx: Context<AppState>| async move {
        init_fluent();

        let path = ctx.url().path().to_owned();
        if path.starts_with("/api/") {
            return ctx.next().await;
        }

        let accept_lang = ctx
            .req()
            .headers()
            .get(header::ACCEPT_LANGUAGE)
            .and_then(|v| v.to_str().ok())
            .map(ToOwned::to_owned);

        if path == "/" {
            let detected = parse_accept_language(accept_lang.as_deref());
            return Ok(ctx.redirect(&format!("/{detected}/"), StatusCode::FOUND));
        }

        let lang_param = ctx.param("lang").map(ToOwned::to_owned);
        let url_has_lang = lang_param
            .as_deref()
            .is_some_and(is_valid_language);

        let lang = if url_has_lang {
            lang_param.clone().expect("checked")
        } else {
            parse_accept_language(accept_lang.as_deref())
        };

        if lang_param.is_some() && !url_has_lang {
            let last_seg = path.trim_end_matches('/').rsplit('/').next().unwrap_or("");
            let is_file = last_seg.contains('.');
            let suffix = if is_file || path.ends_with('/') {
                ""
            } else {
                "/"
            };
            let query = ctx
                .url()
                .query()
                .map(|q| format!("?{q}"))
                .unwrap_or_default();
            let target = format!("/{lang}{path}{suffix}{query}");
            return Ok(ctx.redirect(&target, StatusCode::FOUND));
        }

        ctx.state_mut().lang = lang;
        ctx.next().await
    })
}
