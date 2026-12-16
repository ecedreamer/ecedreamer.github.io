use dioxus::prelude::*;

use crate::components::section_head::Arrow;
use crate::data::posts::Post;
use crate::Route;

/// One row in a writings list: links to the post's detail page.
#[component]
pub fn PostRow(post: &'static Post) -> Element {
    rsx! {
        Link {
            class: "post-row",
            to: Route::WritingDetail { slug: post.slug.to_string() },
            div { class: "post-meta-col",
                time { class: "article-date", datetime: post.date, "{post.date_display}" }
                span { class: "post-read-time", "{post.reading_minutes} min read" }
            }
            span { class: "post-row-main",
                span { class: "post-row-title", "{post.title}" }
                if !post.summary.is_empty() {
                    span { class: "post-row-summary", "{post.summary}" }
                }
            }
            Arrow {}
        }
    }
}
