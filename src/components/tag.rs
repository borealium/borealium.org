use frosh::prelude::*;

#[component]
pub fn Tag(
    text: String,
    href: String,
    #[props(default = "category".to_owned())] variant: String,
) -> Element {
    rsx! {
        a { class: "tag tag-{variant}", href: "{href}", "{text}" }
    }
}

#[component]
pub fn LanguageTag(text: String, href: String) -> Element {
    rsx! {
        a { class: "tag tag-language", href: "{href}", "{text}" }
    }
}
