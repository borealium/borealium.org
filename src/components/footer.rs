use frosh::prelude::*;

use crate::i18n::{t, t_args};

const LINK_GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "information",
        &[
            ("about-us", "/about/"),
            ("privacy", "/privacy/"),
            ("github", "https://github.com/borealium/borealium.org"),
        ],
    ),
    (
        "documentation",
        &[("maintaining-this-website", "/doc/website/")],
    ),
];

#[component]
pub fn Footer(lang: String) -> Element {
    let year = "2026";
    let copyright = t_args(
        &lang,
        "website-copyright",
        &[("year", year)],
        &format!("© {year} UiT"),
    );

    rsx! {
        footer { class: "footer",
            div {
                img { src: "/static/images/borealium-full-logo.svg", alt: "Borealium" }
                p { class: "copyright", "{copyright}" }
            }
            div { class: "footer-content",
                div { class: "links",
                    for &(group_id, urls) in LINK_GROUPS {
                        div { key: "{group_id}", class: "link-group",
                            span { "{t(&lang, group_id, group_id)}" }
                            ul {
                                for &(id, url) in urls {
                                    {
                                        let href = if url.starts_with("http") {
                                            url.to_owned()
                                        } else {
                                            format!("/{lang}{url}")
                                        };
                                        let label = t(&lang, id, id);
                                        rsx! {
                                            li { key: "{id}",
                                                a { href: "{href}", "{label}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "footer-info",
                    div { class: "info-text",
                        span { "UiT The Arctic University of Norway" }
                        p { "PO Box 6050 Langnes" }
                        p { "N-9037 Tromsø" }
                        p { "Norway" }
                    }
                    svg {
                        class: "star",
                        width: "64",
                        height: "64",
                        view_box: "0 0 64 64",
                        fill: "none",
                        xmlns: "http://www.w3.org/2000/svg",
                        path {
                            d: "M32 0L34.2911 21.0939C34.784 25.632 38.368 29.216 42.9061 29.7089L64 32L42.9061 34.2911C38.368 34.784 34.784 38.368 34.2911 42.9061L32 64L29.7089 42.9061C29.216 38.368 25.632 34.784 21.0939 34.2911L0 32L21.0939 29.7089C25.632 29.216 29.216 25.632 29.7089 21.0939L32 0Z",
                            fill: "#FDFDFD",
                        }
                    }
                }
            }
        }
    }
}
