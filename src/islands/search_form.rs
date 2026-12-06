use frosh::prelude::*;
#[cfg(target_arch = "wasm32")]
use serde::Deserialize;

use crate::types::SearchResult;

#[cfg(target_arch = "wasm32")]
#[derive(Deserialize)]
struct SearchApiResponse {
    #[serde(default)]
    results: Vec<SearchResult>,
}

#[cfg(target_arch = "wasm32")]
fn encode_uri_component(input: &str) -> String {
    js_sys::encode_uri_component(input)
        .as_string()
        .unwrap_or_else(|| input.to_owned())
}

#[cfg(not(target_arch = "wasm32"))]
fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[island]
pub fn SearchForm(lang: String, see_more_text: String, initial_query: String) -> Element {
    let mut query = use_signal(|| initial_query.clone());
    let mut results = use_signal(Vec::<SearchResult>::new);
    let mut show_popover = use_signal(|| false);
    let mut is_loading = use_signal(|| false);
    let mut request_seq = use_signal(|| 0u64);

    let lang_for_input = lang.clone();
    let lang_for_form = lang.clone();
    let lang_for_more = lang.clone();

    let popover_visible = show_popover() && (!results.read().is_empty() || is_loading());
    let popover_class = if popover_visible {
        "search-popover"
    } else {
        "search-popover hidden"
    };
    let current_query = query();
    let encoded_query = encode_uri_component(&current_query);

    rsx! {
        div {
            class: "search-wrapper",
            onclick: move |_| {
                #[cfg(target_arch = "wasm32")]
                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                    if let Ok(Some(nav)) = doc.query_selector(".nav-control") {
                        let _ = nav.class_list().add_1("search-visible");
                    }
                    if let Some(el) = doc.get_element_by_id("search") {
                        if let Ok(input) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(el) {
                            let _ = input.focus();
                        }
                    }
                }
            },
            form {
                action: "/{lang_for_form}/search/",
                class: "search",
                onclick: move |evt| evt.stop_propagation(),
                svg {
                    xmlns: "http://www.w3.org/2000/svg",
                    fill: "none",
                    view_box: "0 0 24 24",
                    stroke_width: "1.5",
                    stroke: "var(--color-text-secondary)",
                    width: "24px",
                    height: "24px",
                    style: "min-width: 24px; min-height: 24px;",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        d: "M21 21l-5.197-5.197m0 0A7.5 7.5 0 105.196 5.196a7.5 7.5 0 0010.607 10.607z",
                    }
                }
                input {
                    id: "search",
                    class: "search-input",
                    name: "q",
                    r#type: "text",
                    placeholder: "",
                    value: "{current_query}",
                    onfocus: move |_| {
                        show_popover.set(true);
                    },
                    onblur: move |_| {
                        #[cfg(target_arch = "wasm32")]
                        {
                            let mut show_pop = show_popover;
                            let cb = wasm_bindgen::closure::Closure::once(move || {
                                if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                                    if let Ok(Some(nav)) = doc.query_selector(".nav-control") {
                                        let _ = nav.class_list().remove_1("search-visible");
                                    }
                                }
                                show_pop.set(false);
                            });
                            if let Some(win) = web_sys::window() {
                                let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
                                    wasm_bindgen::JsCast::unchecked_ref(cb.as_ref()),
                                    200,
                                );
                            }
                            cb.forget();
                        }
                    },
                    oninput: move |evt| {
                        let val = evt.value();
                        query.set(val.clone());
                        let next_seq = request_seq() + 1;
                        request_seq.set(next_seq);

                        if val.trim().chars().count() < 2 {
                            results.set(Vec::new());
                            show_popover.set(false);
                            is_loading.set(false);
                            return;
                        }

                        show_popover.set(true);
                        is_loading.set(true);

                        #[cfg(target_arch = "wasm32")]
                        {
                            let lang_param = lang_for_input.clone();
                            let encoded = encode_uri_component(&val);
                            let url = format!("/api/search?q={encoded}&lang={lang_param}&limit=5");
                            wasm_bindgen_futures::spawn_local(async move {
                                let fetched = fetch_search_results(&url).await;
                                if request_seq() != next_seq {
                                    return;
                                }
                                match fetched {
                                    Ok(items) => results.set(items),
                                    Err(_) => results.set(Vec::new()),
                                }
                                is_loading.set(false);
                            });
                        }
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = &lang_for_input;
                    },
                }
            }
            div {
                class: "{popover_class}",
                hidden: !popover_visible,
                ul { class: "search-results",
                    if is_loading() && results.read().is_empty() {
                        li { class: "search-result loading", "Searching..." }
                    }
                    for item in results.read().iter() {
                        {
                            let icon = match item.kind.as_str() {
                                "resource" => "tag-resource",
                                "category" => "tag-category",
                                "language" => "tag-language",
                                _ => "tag-page",
                            };
                            let key = format!("{}-{}", item.kind, item.id);
                            rsx! {
                                li { key: "{key}", class: "search-result",
                                    a { href: "{item.url}",
                                        img { src: "/static/images/{icon}.svg", alt: "" }
                                        span { "{item.title}" }
                                    }
                                }
                            }
                        }
                    }
                }
                if !results.read().is_empty() {
                    div { class: "search-see-more",
                        a {
                            class: "search-see-more-button",
                            href: "/{lang_for_more}/search/?q={encoded_query}",
                            "{see_more_text}"
                        }
                    }
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
async fn fetch_search_results(url: &str) -> Result<Vec<SearchResult>, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let win = web_sys::window().ok_or_else(|| "no window".to_owned())?;
    let resp_val = JsFuture::from(win.fetch_with_str(url))
        .await
        .map_err(|e| format!("{e:?}"))?;
    let resp: web_sys::Response = resp_val.dyn_into().map_err(|e| format!("{e:?}"))?;
    if !resp.ok() {
        return Err(format!("status {}", resp.status()));
    }
    let text_promise = resp.text().map_err(|e| format!("{e:?}"))?;
    let text_val = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let body = text_val.as_string().unwrap_or_default();
    let parsed: SearchApiResponse = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(parsed.results)
}
