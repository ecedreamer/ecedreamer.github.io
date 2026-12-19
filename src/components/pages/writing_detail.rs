use dioxus::prelude::*;

use crate::components::footer::SiteFooter;
use crate::components::mermaid_loader::MermaidLoader;
use crate::components::section_head::Arrow;
use crate::data::posts::POSTS;
use crate::data::profile;
use crate::paths::instant_scroll_top;
use crate::Route;

#[component]
pub fn WritingDetail(slug: String) -> Element {
    use_effect(|| {
        if let Some(window) = web_sys::window() {
            instant_scroll_top(&window);
        }
    });

    let post = POSTS.iter().find(|post| post.slug == slug);

    match post {
        Some(post) => rsx! {
            document::Title { "{post.title} — {profile::NAME}" }

            main { id: "content", class: "page",
                div { class: "container",
                    article { class: "post",
                        Link { class: "back-link", to: Route::Writings {}, "← All writings" }

                        header { class: "post-head",
                            p { class: "post-meta",
                                time { datetime: post.date, "{post.date_display}" }
                                span { "aria-hidden": "true", " · " }
                                span { "{post.reading_minutes} min read" }
                            }
                            h1 { class: "post-title", "{post.title}" }
                            if !post.summary.is_empty() {
                                p { class: "post-lead", "{post.summary}" }
                            }
                        }

                        div { class: "prose post-body", dangerous_inner_html: "{post.html}" }
                        MermaidLoader { key: "{post.slug}", slug: post.slug }
                    }

                    div { class: "post-end",
                        Link { class: "text-link", to: Route::Writings {}, "← Back to all writings" }
                    }
                }
            }

            div { class: "closing", SiteFooter {} }
        },
        None => rsx! {
            document::Title { "Post not found — {profile::NAME}" }

            main { id: "content", class: "page",
                div { class: "container",
                    p { class: "eyebrow",
                        span { class: "eyebrow-dot", "aria-hidden": "true" }
                        "Not found"
                    }
                    h1 { class: "notfound-title", "That post doesn’t exist." }
                    p { class: "page-lead",
                        "It may have been renamed, or the link may be broken. You can browse everything in the writings index instead."
                    }
                    ul { class: "notfound-links", role: "list",
                        li {
                            Link { class: "text-link", to: Route::Writings {}, "All writings " Arrow {} }
                        }
                        li {
                            Link { class: "text-link", to: Route::Home {}, "Home " Arrow {} }
                        }
                    }
                }
            }

            div { class: "closing", SiteFooter {} }
        },
    }
}
