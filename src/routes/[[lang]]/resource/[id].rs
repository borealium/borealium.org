use frosh::prelude::*;

use crate::components::{Aside, CategoryLabel, DownloadButton, LanguageTag};
use crate::data::categories::get_ui_categories;
use crate::data::keyboard::load_keyboard_preview;
use crate::data::languages::languages_data;
use crate::data::resources::get_resource_by_id;
use crate::data::tts_config::get_tts_config;
use crate::i18n::{autonym, select_locale, t, t_path};
use crate::islands::TtsTest;
use crate::markdown::{get_recent_posts, render_snippet_html};
use crate::state::AppState;
use crate::types::{LinkType, ResourceType};

pub async fn get(mut ctx: Context<AppState>) -> RouteResult {
    let id = ctx.param("id").unwrap_or("").to_owned();
    let Some(resource) = get_resource_by_id(&id) else {
        return Err(HttpError::not_found(format!("Resource not found: {id}")).into());
    };
    let lang = ctx.state().lang.clone();
    let keyboard = if resource.category == "keyboard-layouts" && resource.id != "divvun-keyboard" {
        load_keyboard_preview(&resource.id, &lang).await
    } else {
        None
    };
    ctx.state_mut().resource = Some(resource);
    ctx.state_mut().keyboard = keyboard;
    ctx.state_mut().recent_posts = get_recent_posts(&lang, 3);
    ctx.page().await
}

fn link_type_badge(link_type: Option<&LinkType>, lang: &str) -> Option<(String, &'static str)> {
    let r = |key: &str| t_path(lang, "_includes/resource", key, key);
    match link_type? {
        LinkType::AppleAppStore => Some((r("for-apple-app-store"), "/static/images/ios-logo.png")),
        LinkType::GooglePlayStore => Some((r("for-play-store"), "/static/images/android-logo.png")),
        LinkType::MacOs => Some((r("for-macos"), "/static/images/macos-logo.png")),
        LinkType::Windows => Some((r("for-windows"), "/static/images/windows-logo.png")),
        LinkType::Normal => None,
    }
}

pub async fn page(ctx: Context<AppState>) -> Element {
    let lang = ctx.state().lang.clone();
    let posts = ctx.state().recent_posts.clone();
    let Some(resource) = ctx.state().resource.clone() else {
        return rsx! { p { "Resource not found" } };
    };

    let res_t = |key: &str, fb: &str| t_path(&lang, "_includes/resource", key, fb);
    let cat_t = |key: &str| t_path(&lang, "categories", key, key);
    let lang_t = |key: &str| t_path(&lang, "languages", key, &autonym(key));

    let name = select_locale(&lang, &resource.name)
        .unwrap_or(&resource.id)
        .to_owned();
    let description = select_locale(&lang, &resource.description).map(ToOwned::to_owned);
    let desc_html = description.as_deref().map(render_snippet_html);
    let more_info_html = resource
        .more_info
        .as_ref()
        .and_then(|m| select_locale(&lang, m))
        .map(render_snippet_html);

    let is_pahkat = resource.resource_type == ResourceType::Pahkat;
    let tts_cfg = get_tts_config(&resource.id);
    let doc_url = tts_cfg
        .as_ref()
        .map(|c| c.documentation_url.to_owned())
        .or_else(|| resource.documentation_url.clone());

    let meta_desc = description
        .clone()
        .unwrap_or_else(|| format!("{name} - Language technology resource"));

    let mut ui_categories = get_ui_categories();
    ui_categories.sort_by_key(|c| cat_t(c).to_lowercase());

    let ldata = languages_data();
    let mut related_langs: Vec<&str> = ldata
        .languages
        .keys()
        .copied()
        .filter(|tag| !ldata.ui_only.contains(tag))
        .collect();
    related_langs.sort_by_key(|tag| autonym(tag).to_lowercase());
    related_langs.truncate(20);

    let is_relevant_cat =
        resource.category == "keyboard-layouts" || resource.category == "spellers";
    let is_mobile_kbd = is_relevant_cat
        && resource
            .release
            .as_ref()
            .is_some_and(|r| r.platforms.iter().any(|p| p == "mobile"));
    let is_on_dm = resource
        .release
        .as_ref()
        .is_some_and(|r| r.platforms.iter().any(|p| p == "macos" || p == "windows"));

    let news_label = t(&lang, "news", "News");
    let keyboard_data = ctx.state().keyboard.clone();

    rsx! {
        Head {
            title { "{name} | Borealium" }
            meta { name: "description", content: "{meta_desc}" }
            if let Some(ref kbd_data) = keyboard_data
                && !kbd_data.css.is_empty()
            {
                style { dangerous_inner_html: "{kbd_data.css}" }
            }
        }
        div { class: "resource",
            div { class: "content-wrapper",
                div { class: "content",
                    div {
                        CategoryLabel { category: res_t("resource", "Resource") }
                        h1 { "{name}" }
                        if let Some(html) = desc_html {
                            p { class: "description", dangerous_inner_html: "{html}" }
                        }
                    }

                    div { class: "tags-wrapper",
                        a {
                            class: "tag tag-category",
                            href: "/{lang}/category/{resource.category}/",
                            "{cat_t(&resource.category)}"
                        }
                        for ltag in &resource.languages {
                            LanguageTag {
                                key: "{ltag}",
                                text: autonym(ltag),
                                href: format!("/{lang}/language/{ltag}/"),
                            }
                        }
                    }

                    if resource.release.is_some() || doc_url.is_some() {
                        div { class: "meta-wrapper section",
                            if let Some(ref rel) = resource.release {
                                if let Some(ref ver) = rel.version {
                                    div { class: "meta",
                                        span { "{res_t(\"release\", \"Release\")}" }
                                        p { code { "{ver}" } }
                                    }
                                }
                                if !rel.platforms.is_empty() {
                                    {
                                        let platforms_str = rel
                                            .platforms
                                            .iter()
                                            .map(|p| res_t(p, p))
                                            .collect::<Vec<_>>()
                                            .join(", ");
                                        rsx! {
                                            div { class: "meta",
                                                span { "{res_t(\"platforms\", \"Platforms\")}" }
                                                p { "{platforms_str}" }
                                            }
                                        }
                                    }
                                }
                                if let Some(ref authors) = rel.authors
                                    && !authors.is_empty()
                                {
                                    div { class: "meta",
                                        span { "{res_t(\"authors\", \"Authors\")}" }
                                        p { "{authors.join(\", \")}" }
                                    }
                                }
                            }
                            if let Some(ref durl) = doc_url {
                                div { class: "meta",
                                    span { "{res_t(\"documentation\", \"Documentation\")}" }
                                    p {
                                        a { href: "{durl}",
                                            img {
                                                style: "height: 16px; float: left; margin-top: 3px; margin-right: 6px;",
                                                src: "/static/images/tag-page.svg",
                                                alt: "",
                                            }
                                            " {name}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let Some(html) = more_info_html {
                        div { class: "section", dangerous_inner_html: "{html}" }
                    }

                    if is_pahkat {
                        if is_on_dm || is_mobile_kbd {
                            div { class: "downloads",
                                if is_on_dm {
                                    div {
                                        h3 { "{res_t(\"available-on-divvun-manager\", \"Available on Divvun Manager\")}" }
                                        p { "{res_t(\"divvun-manager-description\", \"Install with Divvun Manager.\")}" }
                                        div { style: "margin-top: 16px;",
                                            DownloadButton {
                                                title: res_t("dm-button-title", "Divvun Manager"),
                                                description: Some(res_t("dm-button-description", "for Windows and macOS")),
                                                href: format!("/{lang}/resource/divvun-manager/"),
                                            }
                                        }
                                    }
                                }
                                if is_mobile_kbd {
                                    div {
                                        h3 { "{res_t(\"available-in-divvun-keyboard-app\", \"Available in Divvun Keyboards\")}" }
                                        p { "{res_t(\"divvun-keyboard-description\", \"Install via Divvun Keyboards app.\")}" }
                                        div { style: "margin-top: 16px;",
                                            DownloadButton {
                                                title: res_t("dk-button-title", "Divvun Keyboards"),
                                                description: Some(res_t("dk-button-description", "for iOS and Android")),
                                                href: format!("/{lang}/resource/divvun-keyboard/"),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else if !resource.links.is_empty() {
                        div { class: "downloads",
                            h3 { "{res_t(\"downloads\", \"Downloads\")}" }
                            div { class: "links",
                                for (idx, link) in resource.links.iter().enumerate() {
                                    {
                                        let text = select_locale(&lang, &link.text)
                                            .unwrap_or("")
                                            .to_owned();
                                        let badge = link_type_badge(link.link_type.as_ref(), &lang);
                                        rsx! {
                                            DownloadButton {
                                                key: "{idx}",
                                                title: text,
                                                description: badge.as_ref().map(|(txt, _)| txt.clone()),
                                                img_src: badge.as_ref().map(|(_, src)| (*src).to_owned()),
                                                img_alt: Some(String::new()),
                                                href: link.url.clone(),
                                                large: true,
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if let Some(ref kbd_data) = keyboard_data {
                        div { class: "keyboard-embed section",
                            h3 { "{res_t(\"keyboard-layout\", \"Keyboard layout\")}" }
                            JsIsland {
                                module: "KeyboardPicker",
                                export: Some("default".to_owned()),
                                props: kbd_data.props.clone(),
                                ssr_html: kbd_data.ssr_html.clone(),
                                div { class: "keyboard-loading", "Loading keyboard preview..." }
                            }
                        }
                    }

                    if let Some(cfg) = tts_cfg
                        && !cfg.voices.is_empty()
                    {
                        div { class: "section",
                            h3 { "{res_t(\"test-voice\", \"Test the voice!\")}" }
                            TtsTest { voices: cfg.voices }
                        }
                    }
                }

                div { class: "related-documentation",
                    p { class: "description", "{res_t(\"borealium-description\", \"Borealium\")}" }
                    div { class: "categories",
                        dl {
                            dt {
                                img { style: "height: 16px;", src: "/static/images/tag-category.svg", alt: "" }
                                " {res_t(\"categories\", \"Categories\")}"
                            }
                            for key in &ui_categories {
                                dd { key: "{key}",
                                    a {
                                        class: "tag tag-category",
                                        href: "/{lang}/category/{key}/",
                                        "{cat_t(key)}"
                                    }
                                }
                            }
                        }
                        dl {
                            dt {
                                img { style: "height: 16px;", src: "/static/images/tag-language.svg", alt: "" }
                                " {res_t(\"languages\", \"Languages\")}"
                            }
                            for ltag in &related_langs {
                                dd { key: "{ltag}",
                                    a {
                                        class: "tag tag-language",
                                        title: "{lang_t(ltag)}",
                                        href: "/{lang}/language/{ltag}/",
                                        "{autonym(ltag)}"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Aside { category: news_label, posts, lang: lang.clone() }
        }
    }
}
