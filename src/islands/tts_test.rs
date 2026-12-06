use frosh::prelude::*;

use crate::types::TtsVoice;

#[island]
pub fn TtsTest(voices: Vec<TtsVoice>) -> Element {
    let mut selected_idx = use_signal(|| 0usize);
    let mut text = use_signal(|| {
        voices
            .first()
            .map(|v| v.sample_text.clone())
            .unwrap_or_default()
    });
    let mut is_loading = use_signal(|| false);
    let mut error = use_signal(|| Option::<String>::None);
    #[allow(unused_mut)]
    let mut audio_src = use_signal(|| Option::<String>::None);

    let voices_for_select = voices.clone();
    let voices_for_speak = voices.clone();
    let current_text = text();
    let can_speak = !is_loading() && !current_text.trim().is_empty();
    let audio_id = "frosh-tts-audio";

    rsx! {
        div { class: "tts-test",
            if voices.len() > 1 {
                label { class: "tts-voice-select",
                    span { "Voice:" }
                    select {
                        value: "{voices.get(selected_idx()).map(|v| v.name.as_str()).unwrap_or(\"\")}",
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
                        for v in &voices {
                            option { key: "{v.name}", value: "{v.name}", "{v.name}" }
                        }
                    }
                }
            }
            textarea {
                class: "tts-textarea",
                value: "{current_text}",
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
                                audio_src.set(Some(url.clone()));
                                if let Some(el) = web_sys::window()
                                    .and_then(|w| w.document())
                                    .and_then(|d| d.get_element_by_id(audio_id))
                                    && let Ok(audio) =
                                        wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlAudioElement>(el)
                                {
                                    audio.set_src(&url);
                                    audio.load();
                                    let _ = audio.play();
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
                id: "{audio_id}",
                controls: true,
                src: "{audio_src().unwrap_or_default()}",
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
