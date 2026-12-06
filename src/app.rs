use std::path::Path;

use frosh::poem::http::{StatusCode, header};
use frosh::prelude::*;

use crate::i18n::{init_fluent, is_valid_language, parse_accept_language, project_root};
use crate::state::AppState;

pub fn build_app() -> App<AppState> {
    build_app_with_dist(None)
}

pub fn build_app_with_dist(dist_dir: Option<&Path>) -> App<AppState> {
    init_fluent();

    let root = project_root();
    let static_dir = root.join("static");
    let manifest = AssetManifest::from_dir(&static_dir).unwrap_or_default();

    let resolved_dist = dist_dir.map(Path::to_path_buf).or_else(|| {
        let default_dist = root.join("dist");
        default_dist
            .join("frosh-assets.json")
            .is_file()
            .then_some(default_dist)
    });

    let mut app = App::<AppState>::new()
        .asset_manifest(manifest)
        .rsx_app_wrapper(crate::generated::__frosh_routes::_conv_1::app_wrapper)
        .with(
            trailing_slashes(TrailingSlash::Always)
                .with_status(StatusCode::MOVED_PERMANENTLY)
                .exclude_prefix("/api/"),
        );

    if let Some(ref dist) = resolved_dist {
        let dist_assets = dist.join("assets");
        if dist_assets.is_dir() {
            app = app.with(static_files(&dist_assets));
        }
        let manifest_path = dist.join("frosh-assets.json");
        if let Ok(boot) = ClientBootConfig::from_build_manifest(&manifest_path) {
            app = app.client_boot(boot);
        }
    }

    app = app
        .with(static_files(&static_dir))
        .fs_routes(crate::generated::build_fs_router())
        .not_found(|mut ctx: Context<AppState>| async move {
            let path = ctx.url().path().to_owned();
            let first = path.trim_start_matches('/').split('/').next().unwrap_or("");
            let lang = if !first.is_empty() && is_valid_language(first) {
                first.to_owned()
            } else {
                let accept = ctx
                    .req()
                    .headers()
                    .get(header::ACCEPT_LANGUAGE)
                    .and_then(|v| v.to_str().ok());
                parse_accept_language(accept)
            };
            ctx.state_mut().lang = lang.clone();
            let err = HttpError::not_found("Page not found");
            let url = ctx.url().path().to_owned();
            let search_query = ctx.query_param("q").unwrap_or_default();
            let title = crate::i18n::t(&lang, "error-404-title", "404 - Not Found");
            let message = crate::i18n::t(&lang, "error-404-message", "Page not found");
            let suggestion = crate::i18n::t(
                &lang,
                "error-404-suggestion",
                "The page you're looking for doesn't exist or has been moved.",
            );
            let go_home = crate::i18n::t(&lang, "error-go-home", "Go to homepage");
            let body = rsx! {
                Head {
                    title { "{title} | Borealium" }
                }
                div { class: "wrapper",
                    crate::components::Navbar { lang: lang.clone(), url, search_query }
                    div { class: "navbar-offset-wrapper",
                        div { class: "error-page",
                            div { class: "error-content",
                                h1 { class: "error-code", "404" }
                                p { class: "error-message", "{message}" }
                                p { class: "error-suggestion", "{suggestion}" }
                                a { href: "/{lang}/", class: "error-home-link", "{go_home}" }
                            }
                        }
                    }
                    crate::components::Footer { lang: lang.clone() }
                }
            };
            ctx.render_with(body, RenderOptions::default().status(err.status))
        });

    app
}
