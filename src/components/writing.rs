use dioxus::prelude::*;

use crate::components::post_row::PostRow;
use crate::components::section_head::{Arrow, SectionHead};
use crate::data::posts::POSTS;
use crate::Route;

const PREVIEW_COUNT: usize = 3;

/// Home page section: the latest posts with a link to the full writings index.
#[component]
pub fn WritingPreview() -> Element {
    let latest = &POSTS[..POSTS.len().min(PREVIEW_COUNT)];

    rsx! {
        section { class: "section", id: "writing", "aria-labelledby": "writing-title",
            div { class: "container",
                SectionHead { index: "03", title: "Writing", id: "writing-title" }

                p { class: "section-intro",
                    "Notes on Python, software design, distributed systems, and engineering with AI."
                }

                if latest.is_empty() {
                    p { class: "writings-empty", "No posts yet — the first one is on its way." }
                } else {
                    ol { class: "post-list", role: "list",
                        for post in latest {
                            li { key: "{post.slug}", PostRow { post } }
                        }
                    }
                }

                p { class: "section-more",
                    Link { class: "text-link", to: Route::Writings {},
                        "All writings " Arrow {}
                    }
                }
            }
        }
    }
}
