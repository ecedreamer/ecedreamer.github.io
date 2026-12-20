use dioxus::prelude::*;

use crate::components::footer::SiteFooter;
use crate::components::post_row::PostRow;
use crate::components::section_head::Arrow;
use crate::data::posts::POSTS;
use crate::data::profile;
use crate::data::writing::ARTICLES;
use crate::paths::instant_scroll_top;

#[component]
pub fn Writings() -> Element {
    use_effect(|| {
        if let Some(window) = web_sys::window() {
            instant_scroll_top(&window);
        }
    });

    rsx! {
        document::Title { "Writings — {profile::NAME}" }

        main { id: "content", class: "page",
            div { class: "container",
                header { class: "page-head",
                    p { class: "eyebrow",
                        span { class: "eyebrow-dot", "aria-hidden": "true" }
                        "Writing"
                    }
                    h1 { class: "page-title",
                        "Writings"
                        span { class: "brand-dot", "aria-hidden": "true", "." }
                    }
                    p { class: "page-lead",
                        "Longer notes on Python, software design, and backend systems — plus what I’m learning while building with AI. Newer posts are published here; older articles live on LinkedIn."
                    }
                }

                if POSTS.is_empty() {
                    p { class: "writings-empty", "No posts here yet — the first one is on its way." }
                } else {
                    ol { class: "post-list", role: "list",
                        for post in POSTS {
                            li { key: "{post.slug}", PostRow { post } }
                        }
                    }
                }

                section { class: "linkedin-block", "aria-labelledby": "linkedin-title",
                    header { class: "subhead-row",
                        h2 { class: "subhead", id: "linkedin-title", "Also published on LinkedIn" }
                        span { class: "section-rule", "aria-hidden": "true" }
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

        div { class: "closing", SiteFooter {} }
    }
}
