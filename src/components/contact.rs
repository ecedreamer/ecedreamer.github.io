use dioxus::prelude::*;

use crate::components::section_head::{Arrow, SectionHead};
use crate::data::profile;

const EXTERNAL_LINKS: &[(&str, &str)] = &[
    (profile::GITHUB, "GitHub"),
    (profile::LINKEDIN, "LinkedIn"),
    (profile::YOUTUBE, "YouTube"),
];

#[component]
pub fn Contact() -> Element {
    let email_href = format!("mailto:{}", profile::EMAIL);

    rsx! {
        div { class: "closing",
            section { class: "section contact", id: "contact", "aria-labelledby": "contact-title",
                div { class: "container",
                    SectionHead { index: "05", title: "Contact", id: "contact-title" }

                    div { class: "contact-body",
                        p { class: "contact-lead",
                            "I’m always happy to talk about backend architecture, data platforms, Rust, or practical AI engineering — and I’m open to hearing about interesting problems. Email is the best way to reach me."
                        }

                        a { class: "contact-email", href: "{email_href}",
                            "{profile::EMAIL}"
                            Arrow {}
                        }

                        p { class: "contact-meta",
                            span { "{profile::PHONE}" }
                            span { "aria-hidden": "true", "·" }
                            span { "{profile::LOCATION}" }
                        }
                    }
                }
            }

            footer { class: "site-footer",
                div { class: "container footer-inner",
                    p { "© {profile::YEAR} {profile::NAME}. Built with Dioxus and Rust." }
                    ul { class: "footer-links", role: "list", "aria-label": "Elsewhere",
                        for &(href, label) in EXTERNAL_LINKS {
                            li { key: "{label}",
                                a { href: href, target: "_blank", rel: "noopener noreferrer", "{label}" }
                            }
                        }
                        li {
                            a { href: "{email_href}", "Email" }
                        }
                        li {
                            a {
                                href: profile::SOURCE,
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "Source"
                            }
                        }
                    }
                }
            }
        }
    }
}
