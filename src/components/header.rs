use dioxus::prelude::*;

use crate::data::profile;

const NAV_ITEMS: &[(&str, &str)] = &[
    ("#work", "Work"),
    ("#writing", "Writing"),
    ("#experience", "Experience"),
    ("#contact", "Contact"),
];

#[component]
pub fn Header() -> Element {
    rsx! {
        header { class: "site-header",
            div { class: "container header-inner",
                a {
                    class: "brand",
                    href: "#top",
                    "aria-label": "{profile::NAME} — back to top",
                    "{profile::NAME}"
                    span { class: "brand-dot", "aria-hidden": "true", "." }
                }
                nav { "aria-label": "Primary",
                    ul { class: "nav-list", role: "list",
                        for &(href, label) in NAV_ITEMS {
                            li { key: "{href}",
                                a { href: href, "{label}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
