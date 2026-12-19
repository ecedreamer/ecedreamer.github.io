use dioxus::prelude::*;

use crate::components::footer::SiteFooter;
use crate::components::section_head::Arrow;
use crate::data::profile;
use crate::paths::instant_scroll_top;
use crate::Route;

#[component]
pub fn NotFound(segments: Vec<String>) -> Element {
    use_effect(|| {
        if let Some(window) = web_sys::window() {
            instant_scroll_top(&window);
        }
    });

    let path = format!("/{}", segments.join("/"));
    let email_href = format!("mailto:{}", profile::EMAIL);

    rsx! {
        document::Title { "Page not found — {profile::NAME}" }

        main { id: "content", class: "page",
            div { class: "container",
                p { class: "eyebrow",
                    span { class: "eyebrow-dot", "aria-hidden": "true" }
                    "Error 404"
                }
                h1 { class: "notfound-title",
                    "This page doesn’t exist"
                    span { class: "brand-dot", "aria-hidden": "true", "." }
                }
                p { class: "page-lead",
                    "The link may be broken, or the page may have moved. Nothing lives at "
                    code { class: "inline-path", "{path}" }
                    " — try one of these instead:"
                }
                ul { class: "notfound-links", role: "list",
                    li {
                        Link { class: "text-link", to: Route::Home {}, "Home " Arrow {} }
                    }
                    li {
                        Link { class: "text-link", to: Route::Writings {}, "Writings " Arrow {} }
                    }
                    li {
                        a { class: "text-link", href: "{email_href}", "Email" }
                    }
                }
            }
        }

        div { class: "closing", SiteFooter {} }
    }
}
