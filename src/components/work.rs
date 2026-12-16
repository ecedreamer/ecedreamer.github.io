use dioxus::prelude::*;

use crate::components::section_head::{Arrow, SectionHead};
use crate::data::projects::PROJECTS;
use crate::data::profile;

#[component]
pub fn Work() -> Element {
    rsx! {
        section { class: "section", id: "work", "aria-labelledby": "work-title",
            div { class: "container",
                SectionHead { index: "02", title: "Selected work", id: "work-title" }

                div { class: "projects",
                    for (i, project) in PROJECTS.iter().enumerate() {
                        {
                            let index = format!("{:02}", i + 1);
                            let stack = project.stack.join(" / ");
                            rsx! {
                                article { class: "project", key: "{project.title}",
                                    span { class: "project-index", "aria-hidden": "true", "{index}" }
                                    div { class: "project-body",
                                        div { class: "project-head",
                                            h3 { class: "project-title", "{project.title}" }
                                            span { class: "project-year", "{project.year}" }
                                        }
                                        p { class: "project-kicker", "{project.kicker}" }
                                        p { class: "project-desc", "{project.description}" }
                                        div { class: "project-foot",
                                            p { class: "project-stack",
                                                span { class: "sr-only", "Built with: " }
                                                "{stack}"
                                            }
                                            a {
                                                class: "text-link",
                                                href: project.repo,
                                                target: "_blank",
                                                rel: "noopener noreferrer",
                                                "Source on GitHub " Arrow {}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                p { class: "section-more",
                    "More experiments and small utilities live on "
                    a {
                        class: "text-link",
                        href: profile::GITHUB,
                        target: "_blank",
                        rel: "noopener noreferrer",
                        "GitHub " Arrow {}
                    }
                }
            }
        }
    }
}
