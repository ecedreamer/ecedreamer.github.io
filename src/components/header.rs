use dioxus::prelude::*;

use crate::components::section_link::SectionLink;
use crate::data::profile;
use crate::Route;

#[component]
pub fn Header() -> Element {
    let route = use_route::<Route>();
    let on_writings = matches!(route, Route::Writings {} | Route::WritingDetail { .. });
    let writings_current = if on_writings { "page" } else { "false" };

    rsx! {
        header { class: "site-header",
            div { class: "container header-inner",
                Link {
                    class: "brand",
                    to: Route::Home {},
                    "aria-label": "{profile::NAME} — back to top",
                    "{profile::NAME}"
                    span { class: "brand-dot", "aria-hidden": "true", "." }
                }
                nav { "aria-label": "Primary",
                    ul { class: "nav-list", role: "list",
                        li { SectionLink { section: "work", label: "Work" } }
                        li {
                            Link {
                                to: Route::Writings {},
                                "aria-current": writings_current,
                                "Writings"
                            }
                        }
                        li { SectionLink { section: "experience", label: "Experience" } }
                        li { SectionLink { section: "contact", label: "Contact" } }
                    }
                }
            }
        }
    }
}
