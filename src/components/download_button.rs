use frosh::prelude::*;

#[component]
pub fn DownloadButton(
    title: String,
    href: String,
    #[props(default)] tooltip: Option<String>,
    #[props(default)] description: Option<String>,
    #[props(default)] img_src: Option<String>,
    #[props(default)] img_alt: Option<String>,
    #[props(default)] large: bool,
) -> Element {
    let cls = if large {
        "download-button large"
    } else {
        "download-button"
    };
    let alt_text = img_alt.unwrap_or_default();
    rsx! {
        a {
            class: "{cls}",
            href: "{href}",
            title: tooltip,
            if let Some(src) = img_src {
                img { src: "{src}", alt: "{alt_text}" }
            }
            div { class: "button-text",
                span { "{title}" }
                if let Some(desc) = description {
                    div { "{desc}" }
                }
            }
        }
    }
}
