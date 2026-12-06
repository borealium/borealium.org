use frosh::prelude::*;

#[component]
pub fn CategoryLabel(category: String) -> Element {
    rsx! {
        div { class: "category-label",
            span { "{category}" }
        }
    }
}

#[component]
pub fn TagLabel(text: String) -> Element {
    rsx! {
        div { class: "tag-label", "{text}" }
    }
}
