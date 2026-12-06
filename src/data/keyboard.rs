use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use frosh::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::OnceCell;

use crate::i18n::{make_fallbacks, project_root};

const CACHE_TTL: Duration = Duration::from_secs(600);

#[derive(Clone, Debug)]
pub struct KeyboardPageData {
    pub kbd: String,
    pub props: Value,
    pub ssr_html: Option<String>,
    pub css: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ComboTreeResult {
    combos: Value,
    default_file: Value,
    default_platform: Value,
    default_variant: Value,
}

struct CachedKeyboard {
    fetched_at: Instant,
    data: KeyboardPageData,
}

static JS_BRIDGE: OnceLock<JsBridge> = OnceLock::new();
static KEYBOARD_CSS: OnceCell<String> = OnceCell::const_new();
static KEYBOARD_CACHE: OnceLock<Mutex<HashMap<(String, String), CachedKeyboard>>> = OnceLock::new();

pub fn js_bridge() -> &'static JsBridge {
    JS_BRIDGE.get_or_init(|| {
        let root = project_root();
        let mut cfg = JsBridgeConfig::for_project(&root)
            .allow_net([
                "raw.githubusercontent.com",
                "api.github.com",
                "github.com",
                "objects.githubusercontent.com",
                "jsr.io",
                "registry.npmjs.org",
            ])
            .call_timeout(Duration::from_secs(20))
            .max_restarts(3);
        cfg.allow_env.push("GITHUB_TOKEN".to_owned());
        JsBridge::new(cfg)
    })
}

async fn load_keyboard_css() -> String {
    KEYBOARD_CSS
        .get_or_init(|| async {
            match js_bridge()
                .get::<String>("@divvun/keyboard", "keyboardCss")
                .await
            {
                Ok(css) => css,
                Err(err) => {
                    tracing::warn!("failed to load @divvun/keyboard keyboardCss: {err}");
                    String::new()
                }
            }
        })
        .await
        .clone()
}

pub async fn load_keyboard_preview(resource_id: &str, lang: &str) -> Option<KeyboardPageData> {
    let kbd = resource_id.strip_prefix("keyboard-").unwrap_or(resource_id);
    let cache = KEYBOARD_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (kbd.to_owned(), lang.to_owned());

    if let Ok(guard) = cache.lock()
        && let Some(entry) = guard.get(&key)
        && entry.fetched_at.elapsed() < CACHE_TTL
    {
        return Some(entry.data.clone());
    }

    let bridge = js_bridge();
    let default_platform: String = bridge
        .get("@divvun/keyboard", "DEFAULT_PLATFORM")
        .await
        .unwrap_or_else(|_| "macos".to_owned());
    let default_variant: String = bridge
        .get("@divvun/keyboard", "DEFAULT_VARIANT")
        .await
        .unwrap_or_else(|_| "default".to_owned());

    let preferred_langs = make_fallbacks(lang);
    let tree: ComboTreeResult = match bridge
        .call(
            "@divvun/keyboard",
            "buildKeyboardComboTree",
            json!([
                {
                    "kbd": kbd,
                    "layout": "",
                    "platform": default_platform,
                    "variant": default_variant,
                },
                {
                    "preferredLangs": preferred_langs,
                }
            ]),
        )
        .await
    {
        Ok(res) => res,
        Err(err) => {
            tracing::warn!("buildKeyboardComboTree({kbd}) failed: {err}");
            return None;
        }
    };

    let props = json!({
        "kbd": kbd,
        "combos": tree.combos,
        "initialFile": tree.default_file,
        "initialPlatform": tree.default_platform,
        "initialVariant": tree.default_variant,
        "initialLayer": "default",
        "requestedWidth": 900,
    });

    let ssr_html = match bridge
        .render_island(
            "./js_islands/KeyboardPicker.tsx",
            Some("default"),
            &props,
            JsRenderFramework::Preact,
        )
        .await
    {
        Ok(html) => Some(html),
        Err(err) => {
            tracing::warn!(
                "SSR render of KeyboardPicker({kbd}) failed, falling back to client mount: {err}"
            );
            None
        }
    };

    let css = load_keyboard_css().await;
    let data = KeyboardPageData {
        kbd: kbd.to_owned(),
        props,
        ssr_html,
        css,
    };

    if let Ok(mut guard) = cache.lock() {
        guard.insert(
            key,
            CachedKeyboard {
                fetched_at: Instant::now(),
                data: data.clone(),
            },
        );
    }

    Some(data)
}
