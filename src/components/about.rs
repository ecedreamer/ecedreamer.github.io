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
                            "I’m a software engineer and architect based in {profile::CITY}. For more than thirteen years I’ve been building backend systems where data volume, latency, and reliability are the hard problems."
                        }
                        p {
                            "Today I work on the core SIEM engine at Guardsix (formerly Logpoint). My work spans the data platform — ingestion, parsing, search, analytics, and alerting — and I was technical lead for the Anomaly Detection Engine, designing its architecture from proof of concept through delivery. I also work on the Agent Management Console, which manages fleets of log-collection agents in distributed SIEM deployments. Day to day that means Rust, Java, Python, Go, and C, wired together with Kafka, ZeroMQ, and Lucene."
                        }
                        p {
                            "Before that I co-founded Sarobar Technology and led its engineering team for five years, delivering web platforms and distributed systems with Django, FastAPI, React, and Flutter. I have also taught software design at Softwarica College and computer and electronics engineering at Cosmos College, and trained more than a thousand developers in Python and Django."
                        }
                        p {
                            "Outside of my day job I write about Python and software design, and I build open-source projects to learn new tools properly — most recently RAG applications, LLM agents, and ML-based anomaly and intrusion detection."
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
