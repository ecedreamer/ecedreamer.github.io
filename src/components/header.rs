use dioxus::prelude::*;

use crate::components::section_link::SectionLink;
use crate::data::profile;
use crate::Route;

#[component]
pub fn Header() -> Element {
    let route = use_route::<Route>();
    let mut open = use_signal(|| false);
    let is_open = open();

    let on_writings = matches!(route, Route::Writings {} | Route::WritingDetail { .. });
    let on_experience = matches!(route, Route::Experience {});
    let writings_current = if on_writings { "page" } else { "false" };
    let experience_current = if on_experience { "page" } else { "false" };
    let header_class = if is_open {
        "site-header is-open"
    } else {
        "site-header"
    };
    let expanded = if is_open { "true" } else { "false" };
    let toggle_label = if is_open { "Close menu" } else { "Open menu" };
    let email_href = format!("mailto:{}", profile::EMAIL);

    rsx! {
        // Rendered outside <header>: its backdrop-filter would otherwise become the
        // containing block for this fixed-position overlay.
        if is_open {
            button {
                class: "nav-scrim",
                r#type: "button",
                tabindex: "-1",
                "aria-hidden": "true",
                onclick: move |_| open.set(false),
            }
        }

        header {
            class: "{header_class}",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape {
                    open.set(false);
                }
            },

            div { class: "container header-inner",
                Link {
                    class: "brand",
                    to: Route::Home {},
                    onclick: move |_| open.set(false),
                    span { class: "brand-mark", "aria-hidden": "true", "DN" }
                    span { class: "brand-text",
                        span { class: "brand-name",
                            "{profile::NAME}"
                            span { class: "brand-dot", "aria-hidden": "true", "." }
                        }
                        span { class: "brand-role", "Software Engineer & Architect" }
                    }
                }

                button {
                    class: "menu-toggle",
                    r#type: "button",
                    "aria-expanded": "{expanded}",
                    "aria-controls": "primary-nav",
                    "aria-label": "{toggle_label}",
                    onclick: move |_| open.toggle(),
                    span { class: "menu-toggle-box", "aria-hidden": "true",
                        span { class: "menu-toggle-line" }
                        span { class: "menu-toggle-line" }
                        span { class: "menu-toggle-line" }
                    }
                }

                nav {
                    id: "primary-nav",
                    class: "primary-nav",
                    "aria-label": "Primary",
                    onclick: move |_| open.set(false),
                    ul { class: "nav-list", role: "list",
                        li { SectionLink { section: "work", label: "Work", index: "01" } }
                        li {
                            Link {
                                to: Route::Writings {},
                                "aria-current": writings_current,
                                span { class: "nav-index", "aria-hidden": "true", "02" }
                                span { class: "nav-label", "Writings" }
                            }
                        }
                        li {
                            Link {
                                to: Route::Experience {},
                                "aria-current": experience_current,
                                span { class: "nav-index", "aria-hidden": "true", "03" }
                                span { class: "nav-label", "Experience" }
                            }
                        }
                        li { SectionLink { section: "contact", label: "Contact", index: "04" } }
                    }

                    div { class: "nav-panel-foot",
                        p { class: "nav-foot-label", "Get in touch" }
                        a { class: "nav-foot-email", href: "{email_href}", "{profile::EMAIL}" }
                        p { class: "nav-foot-meta", "{profile::LOCATION}" }
                    }
                }
            }
        }
    }
}
