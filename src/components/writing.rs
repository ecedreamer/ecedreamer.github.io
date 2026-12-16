use dioxus::prelude::*;

use crate::components::section_head::{Arrow, SectionHead};
use crate::data::writing::ARTICLES;

#[component]
pub fn Writing() -> Element {
    rsx! {
        section { class: "section", id: "writing", "aria-labelledby": "writing-title",
            div { class: "container",
                SectionHead { index: "03", title: "Writing", id: "writing-title" }

                p { class: "section-intro",
                    "I write about Python, software design, and the ideas I’m learning by building. These were published on LinkedIn."
                }

                ol { class: "articles", role: "list",
                    for article in ARTICLES {
                        li { key: "{article.url}",
                            a {
                                class: "article",
                                href: article.url,
                                target: "_blank",
                                rel: "noopener noreferrer",
                                time { class: "article-date", datetime: article.date_time, "{article.date}" }
                                span { class: "article-title", "{article.title}" }
                                Arrow {}
                            }
                        }
                    }
                }
            }
        }
    }
}
