use frosh::prelude::*;

use crate::data::languages::all_language_variants;
use crate::i18n::strip_lang_prefix;
use crate::state::AppState;

pub fn app_wrapper(ctx: &Context<AppState>, children: Element) -> Element {
    let state = ctx.state();
    let lang = if state.lang.is_empty() {
        "en"
    } else {
        state.lang.as_str()
    };
    let dir = if lang == "yi" { "rtl" } else { "ltr" };

    let title = state
        .meta
        .title
        .as_deref()
        .unwrap_or("Borealium - Language Technology Resources");
    let description = state
        .meta
        .description
        .as_deref()
        .unwrap_or("Language technology tools and resources for Nordic and minority languages");
    let image = state
        .meta
        .image
        .as_deref()
        .unwrap_or("https://borealium.org/static/images/borealium-og.png");

    let base_url = "https://borealium.org";
    let pathname = ctx.url().path();
    let trailing_path = if pathname == "/" || pathname.ends_with('/') {
        pathname.to_owned()
    } else {
        format!("{pathname}/")
    };
    let canonical_url = format!("{base_url}{trailing_path}");
    let path_without_lang = strip_lang_prefix(&trailing_path);
    let styles_href = ctx.asset("/styles.css");
    let variants = all_language_variants();

    rsx! {
        Document { lang: "{lang}", dir: "{dir}",
            head {
                meta { charset: "utf-8" }
                meta { name: "viewport", content: "width=device-width, initial-scale=1.0" }
                link { rel: "icon", href: "/favicon.svg", r#type: "image/svg+xml" }
                title { "{title}" }
                link { rel: "stylesheet", href: "{styles_href}" }

                meta { name: "description", content: "{description}" }
                link { rel: "canonical", href: "{canonical_url}" }

                meta { property: "og:type", content: "website" }
                meta { property: "og:site_name", content: "Borealium" }
                meta { property: "og:title", content: "{title}" }
                meta { property: "og:description", content: "{description}" }
                meta { property: "og:image", content: "{image}" }
                meta { property: "og:url", content: "{canonical_url}" }
                meta { property: "og:locale", content: "{lang}" }

                meta { name: "twitter:card", content: "summary_large_image" }
                meta { name: "twitter:title", content: "{title}" }
                meta { name: "twitter:description", content: "{description}" }
                meta { name: "twitter:image", content: "{image}" }

                for variant in variants {
                    link {
                        key: "{variant}",
                        rel: "alternate",
                        hreflang: "{variant}",
                        href: "{base_url}/{variant}{path_without_lang}",
                    }
                }
                link {
                    rel: "alternate",
                    hreflang: "x-default",
                    href: "{base_url}{path_without_lang}",
                }

                link { rel: "preconnect", href: "https://fonts.googleapis.com" }
                link {
                    rel: "preconnect",
                    href: "https://fonts.gstatic.com",
                    crossorigin: "anonymous",
                }
                link {
                    href: "https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=Noto+Sans:wght@300;400;500;600;700&family=Noto+Sans+Hebrew:wght@400;500;600;700&display=swap",
                    rel: "stylesheet",
                }
                link {
                    href: "https://cdn.jsdelivr.net/npm/iosevka-webfont@14.0.0/iosevka.css",
                    rel: "stylesheet",
                }
                script {
                    defer: true,
                    "data-domain": "borealium.org",
                    src: "https://plausible.io/js/script.js",
                }
            }
            body { {children} }
        }
    }
}
