use frosh::prelude::*;
#[cfg(target_arch = "wasm32")]
use serde::Deserialize;

use crate::types::LanguageNode;

const MAP_WIDTH: f64 = 760.0;
const MAP_HEIGHT: f64 = 460.0;

fn project_nordic(lon: f64, lat: f64) -> (f64, f64) {
    let lon_min = -26.0;
    let lon_max = 42.0;
    let lat_min_rad = 54.0_f64.to_radians();
    let lat_max_rad = 72.5_f64.to_radians();
    let merc = |phi: f64| ((std::f64::consts::FRAC_PI_4) + phi / 2.0).tan().ln();
    let y_min = merc(lat_min_rad);
    let y_max = merc(lat_max_rad);

    let x = ((lon - lon_min) / (lon_max - lon_min)) * MAP_WIDTH;
    let clamped_lat = lat.clamp(-85.0, 85.0).to_radians();
    let y = (1.0 - (merc(clamped_lat) - y_min) / (y_max - y_min)) * MAP_HEIGHT;
    (x, y)
}

#[cfg(target_arch = "wasm32")]
#[derive(Deserialize)]
struct GeoCollection {
    features: Vec<GeoFeature>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Deserialize)]
struct GeoFeature {
    geometry: Option<GeoGeometry>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Deserialize)]
struct GeoGeometry {
    #[serde(rename = "type")]
    geom_type: String,
    coordinates: serde_json::Value,
}

#[cfg(target_arch = "wasm32")]
fn ring_to_svg_path(ring: &[serde_json::Value]) -> Option<String> {
    let mut in_nordic = false;
    let mut pts = Vec::with_capacity(ring.len());
    for pt in ring {
        let arr = pt.as_array()?;
        let lon = arr.first()?.as_f64()?;
        let lat = arr.get(1)?.as_f64()?;
        if (-26.0..=50.0).contains(&lon) && (52.0..=78.0).contains(&lat) {
            in_nordic = true;
        }
        pts.push(project_nordic(lon, lat));
    }
    if !in_nordic || pts.len() < 3 {
        return None;
    }
    let mut d = String::new();
    for (idx, (x, y)) in pts.iter().enumerate() {
        if idx == 0 {
            d.push_str(&format!("M{x:.1},{y:.1}"));
        } else {
            d.push_str(&format!("L{x:.1},{y:.1}"));
        }
    }
    d.push('Z');
    Some(d)
}

#[cfg(target_arch = "wasm32")]
fn build_svg_paths(geojson: &str) -> Vec<String> {
    let Ok(col) = serde_json::from_str::<GeoCollection>(geojson) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    for feat in col.features {
        let Some(geom) = feat.geometry else { continue };
        match geom.geom_type.as_str() {
            "Polygon" => {
                if let Some(rings) = geom.coordinates.as_array() {
                    for ring in rings {
                        if let Some(arr) = ring.as_array()
                            && let Some(p) = ring_to_svg_path(arr)
                        {
                            paths.push(p);
                        }
                    }
                }
            }
            "MultiPolygon" => {
                if let Some(polys) = geom.coordinates.as_array() {
                    for poly in polys {
                        if let Some(rings) = poly.as_array() {
                            for ring in rings {
                                if let Some(arr) = ring.as_array()
                                    && let Some(p) = ring_to_svg_path(arr)
                                {
                                    paths.push(p);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    paths
}

#[island]
pub fn LanguageMap(base_nodes: Vec<LanguageNode>, lang: String) -> Element {
    #[allow(unused_mut)]
    let mut map_paths = use_signal(Vec::<String>::new);
    #[allow(unused_mut)]
    let mut map_ready = use_signal(|| false);
    let mut show_autonyms = use_signal(|| true);
    let mut expanded = use_signal(|| false);
    let mut hovered_code = use_signal(|| Option::<String>::None);

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(json) = fetch_geojson("/static/geo/nordic.json").await {
                let paths = build_svg_paths(&json);
                if !paths.is_empty() {
                    map_paths.set(paths);
                    map_ready.set(true);
                }
            }
        });
    });

    let container_style = if expanded() {
        "position: fixed; inset: 0; z-index: 10000; background: #001829; padding: 24px; display: flex; flex-direction: column;"
    } else {
        "position: relative; min-height: 412px; width: 100%;"
    };

    rsx! {
        div {
            class: "language-map-container",
            style: "{container_style}",
            if map_ready() {
                div {
                    class: "frosh-language-map",
                    style: "position: relative; width: 100%; height: 100%; min-height: 412px; background: #00233a; border-radius: 8px; overflow: hidden;",
                    button {
                        r#type: "button",
                        class: "map-toggle-expand",
                        title: if expanded() { "Collapse map" } else { "Expand map" },
                        style: "position: absolute; top: 12px; right: 12px; z-index: 10; padding: 6px 10px; border-radius: 999px; border: 1px solid rgba(255,255,255,0.25); background: rgba(0,24,41,0.85); color: #fff; cursor: pointer; font-size: 12px;",
                        onclick: move |_| expanded.set(!expanded()),
                        if expanded() { "Close" } else { "Expand" }
                    }
                    button {
                        r#type: "button",
                        class: "map-toggle-labels",
                        title: "Toggle language labels",
                        style: "position: absolute; bottom: 12px; right: 12px; z-index: 10; padding: 6px 10px; border-radius: 999px; border: 1px solid rgba(255,255,255,0.25); background: rgba(0,24,41,0.85); color: #01fdc1; cursor: pointer; font-size: 12px;",
                        onclick: move |_| show_autonyms.set(!show_autonyms()),
                        if show_autonyms() { "Autonyms" } else { "Translated" }
                    }
                    svg {
                        view_box: "0 0 {MAP_WIDTH} {MAP_HEIGHT}",
                        style: "width: 100%; height: 100%; min-height: 412px; display: block;",
                        g { class: "landmasses",
                            for (idx, d) in map_paths.read().iter().enumerate() {
                                path {
                                    key: "{idx}",
                                    d: "{d}",
                                    fill: "#0b3b5b",
                                    stroke: "#1d5e87",
                                    stroke_width: "0.8",
                                }
                            }
                        }
                        g { class: "language-pins",
                            for node in &base_nodes {
                                {
                                    let (x, y) = project_nordic(node.coordinates[0], node.coordinates[1]);
                                    let is_hovered = hovered_code().as_deref() == Some(node.code.as_str());
                                    let (dx, dy, anchor) = match node.label_position.as_str() {
                                        "left" => (-10.0, 4.0, "end"),
                                        "right" => (10.0, 4.0, "start"),
                                        "bottom" => (0.0, 18.0, "middle"),
                                        _ => (0.0, -10.0, "middle"),
                                    };
                                    let label = if show_autonyms() {
                                        node.autonym.as_str()
                                    } else {
                                        node.title.as_str()
                                    };
                                    let code_enter = node.code.clone();
                                    let href = format!("/{lang}/language/{}/", node.code);
                                    let href_click = href.clone();
                                    let radius = if is_hovered { "7" } else { "5" };
                                    let fill = if is_hovered { "#ffffff" } else { "#01fdc1" };
                                    rsx! {
                                        g {
                                            key: "{node.code}",
                                            class: "language-pin",
                                            "data-href": "{href}",
                                            style: "cursor: pointer;",
                                            onmouseenter: move |_| hovered_code.set(Some(code_enter.clone())),
                                            onmouseleave: move |_| hovered_code.set(None),
                                            onclick: move |_| {
                                                #[cfg(target_arch = "wasm32")]
                                                if let Some(win) = web_sys::window() {
                                                    let _ = win.location().set_href(&href_click);
                                                }
                                                #[cfg(not(target_arch = "wasm32"))]
                                                let _ = &href_click;
                                            },
                                            circle {
                                                cx: "{x:.1}",
                                                cy: "{y:.1}",
                                                r: "{radius}",
                                                fill: "{fill}",
                                                stroke: "#001829",
                                                stroke_width: "1.5",
                                            }
                                            text {
                                                x: "{x + dx:.1}",
                                                y: "{y + dy:.1}",
                                                text_anchor: "{anchor}",
                                                fill: "#ffffff",
                                                font_size: "13",
                                                font_weight: if is_hovered { "700" } else { "500" },
                                                style: "paint-order: stroke; stroke: #001829; stroke-width: 3px; user-select: none;",
                                                "{label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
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

#[cfg(target_arch = "wasm32")]
async fn fetch_geojson(url: &str) -> Result<String, String> {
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
    Ok(text_val.as_string().unwrap_or_default())
}
