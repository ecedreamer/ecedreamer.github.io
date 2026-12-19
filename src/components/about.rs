use dioxus::prelude::*;

use crate::components::section_head::SectionHead;
use crate::data::profile;
use crate::data::toolkit::TOOLKIT;

const PORTRAIT: Asset = asset!("/assets/profile.jpg");

#[component]
pub fn About() -> Element {
    rsx! {
        section { class: "section", id: "about", "aria-labelledby": "about-title",
            div { class: "container",
                SectionHead { index: "01", title: "About", id: "about-title" }

                div { class: "about-grid",
                    div { class: "prose",
                        p { class: "prose-lead",
                            "I’m a software engineer based in {profile::CITY}. For more than thirteen years I’ve been building backend software — mostly data-heavy systems where reliability and speed both matter."
                        }
                        p {
                            "Today I work on the core SIEM engine at Guardsix (formerly Logpoint), where I focus on large-scale data ingestion and analytics pipelines, and where I led the design and delivery of a behavioral analytics system. Day to day that means Rust, Java, Python, and C, wired together with Kafka, ZeroMQ, and Lucene — and a lot of Docker."
                        }
                        p {
                            "Before that I co-founded Sarobar Technology and led its engineering team for five years, building custom web and distributed systems with Django, FastAPI, React, and Flutter. I’ve also taught: software design at Softwarica College, computer and electronics engineering at Cosmos College, and Python and Django to more than a thousand developers through training programmes."
                        }
                        p {
                            "Away from work I write about Python and software design, and I build open-source projects to learn new tools properly — lately RAG applications, LLM agents, and anomaly detection."
                        }
                    }

                    figure { class: "portrait",
                        img {
                            src: PORTRAIT,
                            alt: "Portrait of {profile::NAME}",
                            width: "640",
                            height: "640",
                            loading: "lazy",
                            decoding: "async",
                        }
                        figcaption { "{profile::LOCATION}" }
                    }
                }

                div { class: "toolkit",
                    h3 { class: "toolkit-title", "Toolkit" }
                    dl { class: "toolkit-list",
                        for group in TOOLKIT {
                            div { class: "toolkit-row", key: "{group.name}",
                                dt { "{group.name}" }
                                dd { "{group.items.join(\" · \")}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
