use dioxus::prelude::*;

use crate::components::section_head::SectionHead;
use crate::data::experience::{EDUCATION, ROLES};

#[component]
pub fn Experience() -> Element {
    rsx! {
        section { class: "section", id: "experience", "aria-labelledby": "experience-title",
            div { class: "container",
                SectionHead { index: "04", title: "Experience", id: "experience-title" }

                div { class: "roles",
                    for role in ROLES {
                        {
                            let stack = role.stack.map(|items| items.join(" · "));
                            rsx! {
                                article {
                                    class: "role",
                                    key: "{role.organization}-{role.title}",
                                    div { class: "role-meta",
                                        span { class: "role-period", "{role.period}" }
                                        if let Some(location) = role.location {
                                            span { class: "role-location", "{location}" }
                                        }
                                    }
                                    div { class: "role-body",
                                        h3 { class: "role-title", "{role.title}" }
                                        p { class: "role-org", "{role.organization}" }
                                        ul { class: "role-bullets",
                                            for bullet in role.bullets {
                                                li { key: "{bullet}", "{bullet}" }
                                            }
                                        }
                                        if let Some(stack) = stack {
                                            p { class: "role-stack",
                                                span { class: "sr-only", "Technologies: " }
                                                "{stack}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "education",
                    h3 { class: "subhead", "Education" }
                    div { class: "education-list",
                        for item in EDUCATION {
                            div { class: "education-item", key: "{item.degree}",
                                div { class: "role-meta",
                                    span { class: "role-period", "{item.period}" }
                                }
                                div { class: "education-body",
                                    p { class: "education-degree", "{item.degree}" }
                                    p { class: "education-school", "{item.school}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
