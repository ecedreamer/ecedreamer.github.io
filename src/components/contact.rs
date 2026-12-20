use dioxus::prelude::*;

use crate::components::footer::SiteFooter;
use crate::components::section_head::{Arrow, SectionHead};
use crate::data::profile;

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
                            "I’m always open to conversations about backend architecture, data platforms, search infrastructure, Rust, or practical AI engineering — and to hearing about hard problems worth solving. Email is the best way to reach me, or send a message on LinkedIn."
                        }

                        a { class: "contact-email", href: "{email_href}",
                            "{profile::EMAIL}"
                            Arrow {}
                        }

                        p { class: "contact-alt",
                            "Prefer LinkedIn? "
                            a {
                                class: "contact-alt-link",
                                href: profile::LINKEDIN,
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "Send me a message " Arrow {}
                            }
                        }

                        p { class: "contact-meta",
                            span { "{profile::PHONE}" }
                            span { "aria-hidden": "true", "·" }
                            span { "{profile::LOCATION}" }
                        }
                    }
                }
            }

            SiteFooter {}
        }
    }
}
