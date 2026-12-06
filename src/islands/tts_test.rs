use frosh::prelude::*;

use crate::types::TtsVoice;

fn escape_textarea_rcdata(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

#[island]
pub fn TtsTest(voices: Vec<TtsVoice>) -> Element {
    let initial_text = voices
        .first()
        .map(|v| v.sample_text.clone())
        .unwrap_or_default();
    let initial_textarea_html = escape_textarea_rcdata(&initial_text);

    let mut selected_idx = use_signal(|| 0usize);
    let mut text = use_signal(|| initial_text.clone());
    let mut is_loading = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);
    #[cfg(target_arch = "wasm32")]
    let mut last_blob_url = use_signal(|| Option::<String>::None);

    let voices_for_select = voices.clone();
    let voices_for_speak = voices.clone();
    let current_text = text();
    let selected_name = voices
        .get(selected_idx())
        .map(|v| v.name.as_str())
        .unwrap_or("");
    let can_speak = !is_loading() && !current_text.trim().is_empty();

    rsx! {
        div { class: "tts-test",
            if voices.len() > 1 {
                label { class: "tts-voice-select",
                    span { "Voice:" }
                    select {
                        value: "{selected_name}",
                        onchange: move |evt| {
                            let chosen = evt.value();
                            if let Some((idx, voice)) = voices_for_select
                                .iter()
                                .enumerate()
                                .find(|(_, v)| v.name == chosen)
                            {
                                selected_idx.set(idx);
                                text.set(voice.sample_text.clone());
                            }
                        },
                        for (idx, v) in voices.iter().enumerate() {
                            option {
                                key: "{v.name}",
                                value: "{v.name}",
                                selected: idx == selected_idx(),
                                "{v.name}"
                            }
                        }
                    }
                }
            }
            textarea {
                class: "tts-textarea",
                value: "{current_text}",
                dangerous_inner_html: "{initial_textarea_html}",
                oninput: move |evt| text.set(evt.value()),
            }
            button {
                r#type: "button",
                class: "tts-speak-button",
                disabled: !can_speak,
                onclick: move |_| {
                    let Some(_voice) = voices_for_speak.get(selected_idx()).cloned() else {
                        return;
                    };
                    let input_text = text();
                    if input_text.trim().is_empty() {
                        return;
                    }
                    is_loading.set(true);
                    error.set(None);

                    #[cfg(target_arch = "wasm32")]
                    wasm_bindgen_futures::spawn_local(async move {
                        match synthesize_speech(&_voice.api_url, &input_text).await {
                            Ok(url) => {
                                if let Some(prev) = last_blob_url.replace(Some(url.clone())) {
                                    let _ = web_sys::Url::revoke_object_url(&prev);
                                }
                                if let Some(el) = web_sys::window()
                                    .and_then(|w| w.document())
                                    .and_then(|d| d.query_selector(".tts-test .tts-audio").ok().flatten())
                                    && let Ok(audio) =
                                        wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlAudioElement>(el)
                                {
                                    audio.set_src(&url);
                                    audio.load();
                                    if let Ok(play_promise) = audio.play() {
                                        wasm_bindgen_futures::spawn_local(async move {
                                            let _ = wasm_bindgen_futures::JsFuture::from(play_promise)
                                                .await;
                                        });
                                    }
                                }
                            }
                            Err(_) => {
                                error.set(Some(
                                    "Failed to synthesize speech. Please try again.".to_owned(),
                                ));
                            }
                        }
                        is_loading.set(false);
                    });
                },
                if is_loading() { "Generating..." } else { "Speak" }
            }
            if let Some(err_msg) = error() {
                div { class: "tts-error", "{err_msg}" }
            }
            audio {
                controls: true,
                autoplay: true,
                class: "tts-audio",
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
async fn synthesize_speech(api_url: &str, text: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let win = web_sys::window().ok_or_else(|| "no window".to_owned())?;
    let opts = web_sys::RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(web_sys::RequestMode::Cors);
    let headers = web_sys::Headers::new().map_err(|e| format!("{e:?}"))?;
    headers
        .set("Content-Type", "application/json")
        .map_err(|e| format!("{e:?}"))?;
    opts.set_headers(&headers);
    let payload = serde_json::json!({ "text": text }).to_string();
    opts.set_body(&wasm_bindgen::JsValue::from_str(&payload));

    let req =
        web_sys::Request::new_with_str_and_init(api_url, &opts).map_err(|e| format!("{e:?}"))?;
    let resp_val = JsFuture::from(win.fetch_with_request(&req))
        .await
        .map_err(|e| format!("{e:?}"))?;
    let resp: web_sys::Response = resp_val.dyn_into().map_err(|e| format!("{e:?}"))?;
    if !resp.ok() {
        return Err(format!("API error: {}", resp.status()));
    }
    let blob_promise = resp.blob().map_err(|e| format!("{e:?}"))?;
    let blob_val = JsFuture::from(blob_promise)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let blob: web_sys::Blob = blob_val.dyn_into().map_err(|e| format!("{e:?}"))?;
    web_sys::Url::create_object_url_with_blob(&blob).map_err(|e| format!("{e:?}"))
}
