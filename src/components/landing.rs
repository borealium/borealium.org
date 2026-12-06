use frosh::prelude::*;

use crate::components::{CategoryLabel, DownloadButton};
use crate::data::languages::languages_data;
use crate::i18n::{autonym, get_language_title, t, t_path};
use crate::types::LanguageNode;

#[component]
pub fn MainBlock(lang: String) -> Element {
    let data = languages_data();
    let base_nodes: Vec<LanguageNode> = data
        .languages
        .iter()
        .filter(|(tag, info)| info.coordinates.is_some() && !data.ui_only.contains(*tag))
        .map(|(&tag, info)| LanguageNode {
            autonym: autonym(tag),
            title: get_language_title(tag, &lang),
            code: tag.to_owned(),
            coordinates: info.coordinates.expect("filtered Some"),
            label_position: info.label_position.unwrap_or("top").to_owned(),
        })
        .collect();

    let welcome = t_path(&lang, "_components/landing/MainBlock", "welcome", "Welcome");
    let title = t_path(
        &lang,
        "_components/landing/MainBlock",
        "title",
        "Borealium - tools for the small languages of the Nordic countries",
    );
    let description = t_path(
        &lang,
        "_components/landing/MainBlock",
        "description",
        "Borealium gathers all tools and language support for small Nordic languages in one place.",
    );
    let subtitle = t_path(
        &lang,
        "_components/landing/MainBlock",
        "subtitle",
        "Find resources for the languages below:",
    );

    rsx! {
        div { class: "first-cell",
            div { class: "text-group",
                CategoryLabel { category: welcome }
                h2 { "{title}" }
                p { "{description}" }
            }
        }
        div { class: "second-cell",
            h3 {
                img {
                    style: "float: left; margin-top: -1px; margin-right: 8px;",
                    src: "/static/images/tag-language.svg",
                    alt: "",
                }
                "{subtitle}"
            }
            div { class: "language-group",
                JsIsland {
                    module: "LanguageMap",
                    export: Some("default".to_owned()),
                    props: serde_json::json!({ "baseNodes": base_nodes, "lang": lang }),
                    div { class: "language-map-container", style: "min-height: 412px;",
                        div {
                            class: "fallback",
                            style: "display: flex; flex-wrap: wrap; gap: 8px; padding: 32px;",
                            for node in &base_nodes {
                                a {
                                    key: "{node.code}",
                                    class: "download-button",
                                    href: "/{lang}/language/{node.code}/",
                                    title: "{node.title}",
                                    div { class: "button-text",
                                        span { "{node.autonym}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn SecondaryBlock1(lang: String) -> Element {
    let tag = t_path(
        &lang,
        "_components/landing/SecondaryBlock1",
        "tag",
        "Keyboards",
    );
    let title = t_path(
        &lang,
        "_components/landing/SecondaryBlock1",
        "title",
        "Keyboards for mobile phones and tablets",
    );
    let desc = t_path(
        &lang,
        "_components/landing/SecondaryBlock1",
        "description",
        "The app Divvun Keyboards contains keyboards for Sami and other languages. For most languages the keyboard also includes a spelling checker.",
    );
    let btn_desc = t(&lang, "for-ios-and-android", "for iOS and Android");

    rsx! {
        CategoryLabel { category: tag }
        h2 { "{title}" }
        p { "{desc}" }
        div { class: "button-group",
            DownloadButton {
                title: "Divvun Keyboards".to_owned(),
                description: Some(btn_desc),
                href: format!("/{lang}/resource/divvun-keyboard/"),
            }
        }
    }
}

#[component]
pub fn SecondaryBlock2(lang: String) -> Element {
    let tag = t_path(
        &lang,
        "_components/landing/SecondaryBlock2",
        "tag",
        "Manager",
    );
    let title = t_path(
        &lang,
        "_components/landing/SecondaryBlock2",
        "title",
        "One download - the rest is handled automatically",
    );
    let desc = t_path(
        &lang,
        "_components/landing/SecondaryBlock2",
        "description",
        "Divvun Manager is used to install proofing tools, keyboards and more on Windows and macOS computers.",
    );
    let btn_title = t(&lang, "dm-button-title", "Divvun Manager");
    let btn_desc = t(&lang, "dm-button-description", "for Windows and macOS");

    rsx! {
        CategoryLabel { category: tag }
        h2 { "{title}" }
        p { "{desc}" }
        div { class: "button-group",
            DownloadButton {
                title: btn_title,
                description: Some(btn_desc),
                href: format!("/{lang}/resource/divvun-manager/"),
            }
        }
    }
}
