use dioxus::prelude::*;

use crate::data::profile;

const EXTERNAL_LINKS: &[(&str, &str)] = &[
    (profile::GITHUB, "GitHub"),
    (profile::LINKEDIN, "LinkedIn"),
    (profile::YOUTUBE, "YouTube"),
];

#[component]
pub fn SiteFooter() -> Element {
    let email_href = format!("mailto:{}", profile::EMAIL);

    rsx! {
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
