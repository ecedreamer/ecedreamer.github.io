use dioxus::prelude::*;

use crate::components::section_head::Arrow;
use crate::data::profile;

#[component]
pub fn Hero() -> Element {
    let email_href = format!("mailto:{}", profile::EMAIL);

    rsx! {
        section { class: "hero", id: "top", "aria-labelledby": "hero-title",
            div { class: "container",
                p { class: "eyebrow",
                    span { class: "eyebrow-dot", "aria-hidden": "true" }
                    "{profile::ROLE} · {profile::LOCATION}"
                }

                h1 { class: "hero-title", id: "hero-title",
                    "{profile::FIRST_NAME} "
                    em { "{profile::LAST_NAME}" }
                }

                div { class: "hero-body",
                    p { class: "hero-lead",
                        "I design and build data platforms at scale — ingestion pipelines, search and analytics engines, and the distributed services around them. Currently a Senior Software Engineer at Guardsix (formerly Logpoint), working on the core SIEM engine."
                    }

                    dl { class: "hero-facts",
                        div {
                            dt { class: "meta-label", "Currently" }
                            dd { class: "meta-value",
                                "{profile::CURRENT_TITLE}, {profile::CURRENT_COMPANY}"
                            }
                        }
                        div {
                            dt { class: "meta-label", "Experience" }
                            dd { class: "meta-value", "13+ years · Python, Rust, Java, Go" }
                        }
                    }
                }

                ul { class: "hero-links", role: "list", "aria-label": "Contact and profiles",
                    li {
                        a { href: "{email_href}", "Email " Arrow {} }
                    }
                    li {
                        a { href: profile::GITHUB, target: "_blank", rel: "noopener noreferrer",
                            "GitHub " Arrow {}
                        }
                    }
                    li {
                        a { href: profile::LINKEDIN, target: "_blank", rel: "noopener noreferrer",
                            "LinkedIn " Arrow {}
                        }
                    }
                    li {
                        a { href: profile::YOUTUBE, target: "_blank", rel: "noopener noreferrer",
                            "YouTube " Arrow {}
                        }
                    }
                }
            }
        }
    }
}
