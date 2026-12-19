use dioxus::prelude::*;

use crate::components::section_head::{Arrow, SectionHead};
use crate::data::experience::COMPANIES;
use crate::paths::set_pending_section;
use crate::Route;

/// Home page section: a compact highlight of the career.
/// The current role is featured; earlier companies link straight to their
/// section on the full `/experience` page.
#[component]
pub fn ExperiencePreview() -> Element {
    let featured = COMPANIES.first();
    let earlier = COMPANIES.iter().skip(1).collect::<Vec<_>>();

    let featured_meta = featured.and_then(|company| {
        let position = company.positions.first()?;
        let mut parts = vec![position.period_display.to_string()];
        let location = if !position.location.is_empty() {
            position.location
        } else {
            company.location
        };
        if !location.is_empty() {
            parts.push(location.to_string());
        }
        Some(parts.join(" · "))
    });

    rsx! {
        section { class: "section", id: "experience", "aria-labelledby": "experience-title",
            div { class: "container",
                SectionHead { index: "04", title: "Experience", id: "experience-title" }

                if let Some(company) = featured {
                    if let Some(highlight) = &company.highlight {
                        div { class: "xp-feature",
                            p { class: "xp-eyebrow", "Currently" }
                            if let Some(position) = company.positions.first() {
                                h3 { class: "xp-role", "{position.title}" }
                            }
                            p { class: "xp-company", "{company.name}" }
                            if let Some(meta) = &featured_meta {
                                p { class: "xp-meta", "{meta}" }
                            }
                            p { class: "xp-scope", "{highlight.scope}" }
                            if !highlight.focus.is_empty() {
                                p { class: "xp-focus", "{highlight.focus.join(\" · \")}" }
                            }
                            if !highlight.stack.is_empty() {
                                p { class: "xp-stack", "{highlight.stack.join(\" · \")}" }
                            }
                        }
                    }
                }

                if !earlier.is_empty() {
                    ol { class: "xp-earlier", role: "list",
                        for company in earlier {
                            {
                                let slug = company.slug;
                                let role_title = company
                                    .positions
                                    .first()
                                    .map(|position| position.title)
                                    .unwrap_or(company.short_name);
                                rsx! {
                                    li { key: "{company.slug}",
                                        Link {
                                            class: "xp-row",
                                            to: Route::Experience {},
                                            onclick: move |_| set_pending_section(slug),
                                            span { class: "xp-row-period", "{company.period_display}" }
                                            span { class: "xp-row-main",
                                                span { class: "xp-row-role", "{role_title}" }
                                                span { class: "xp-row-company", "{company.name}" }
                                            }
                                            Arrow {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                p { class: "section-more",
                    Link { class: "text-link", to: Route::Experience {},
                        "Full experience — teams, products & stack " Arrow {}
                    }
                }
            }
        }
    }
}
