use frosh::prelude::*;

use crate::components::CategoryLabel;
use crate::i18n::t;
use crate::types::SimplePost;

#[component]
pub fn Aside(category: String, posts: Vec<SimplePost>, lang: String) -> Element {
    let read_more = t(&lang, "read-more", "Read more");
    rsx! {
        div { class: "aside",
            CategoryLabel { category }
            for post in posts {
                div { key: "{post.id}", class: "aside-block",
                    div { class: "aside-block-text", dir: "auto",
                        h3 {
                            img {
                                style: "height: 16px; float: left; margin-top: 1px; margin-right: 6px;",
                                src: "/static/images/tag-page.svg",
                                alt: "",
                            }
                            " {post.title}"
                        }
                        if let Some(excerpt) = &post.excerpt {
                            p { "{excerpt}" }
                        }
                    }
                    a { href: "{post.url}", "{read_more}" }
                }
            }
        }
    }
}
