use dioxus::prelude::*;

#[component]
pub fn SectionHead(index: &'static str, title: &'static str, id: &'static str) -> Element {
    rsx! {
        header { class: "section-head",
            span { class: "section-index", "aria-hidden": "true", "{index}" }
            h2 { class: "section-title", id: id, "{title}" }
            span { class: "section-rule", "aria-hidden": "true" }
        }
    }
}

#[component]
pub fn Arrow() -> Element {
    rsx! {
        span { class: "arrow", "aria-hidden": "true", "↗" }
    }
}
