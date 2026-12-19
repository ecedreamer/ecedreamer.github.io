use dioxus::prelude::*;

use crate::components::section_head::Arrow;
use crate::data::experience::{pretty_link, Company, Position, Product};

/// One company on the `/experience` page: header, positions, then its teams,
/// products, contributions and one combined Tech Stacks/Tools list.
#[component]
pub fn CompanySection(index: usize, company: &'static Company) -> Element {
    let index_label = format!("{:02}", index + 1);
    let website = pretty_link(company.website);
    let has_website = !company.website.is_empty();

    rsx! {
        section {
            class: "company",
            id: "{company.slug}",
            "data-company": "{company.slug}",
            "aria-labelledby": "company-{company.slug}",

            header { class: "company-head",
                div { class: "company-title-row",
                    span { class: "company-index", "aria-hidden": "true", "{index_label}" }
                    h2 { class: "company-name", id: "company-{company.slug}", "{company.name}" }
                }

                p { class: "company-meta",
                    span { "{company.period_display}" }
                    if !company.duration.is_empty() {
                        span { "aria-hidden": "true", "·" }
                        span { "{company.duration}" }
                    }
                    if !company.location.is_empty() {
                        span { "aria-hidden": "true", "·" }
                        span { "{company.location}" }
                    }
                    span { "aria-hidden": "true", "·" }
                    span { class: "company-kind", "{company.kind}" }
                }

                div { class: "company-positions",
                    for position in company.positions {
                        {
                            let meta = position_meta(position);
                            rsx! {
                                div { class: "company-position", key: "{position.title}-{position.period_display}",
                                    p { class: "position-title", "{position.title}" }
                                    p { class: "position-meta", "{meta}" }
                                }
                            }
                        }
                    }
                }

                div { class: "company-about-row",
                    p { class: "company-about", "{company.about}" }
                    if has_website {
                        a {
                            class: "text-link company-site",
                            href: company.website,
                            target: "_blank",
                            rel: "noopener noreferrer",
                            "{website} " Arrow {}
                        }
                    }
                }
            }

            div { class: "teams",
                for (team_index, team) in company.teams.iter().enumerate() {
                    {
                        let team_label = format!("Team {:02}", team_index + 1);
                        let team_period = if team.duration.is_empty() {
                            team.period_display.to_string()
                        } else {
                            format!("{} · {}", team.period_display, team.duration)
                        };
                        rsx! {
                            div { class: "team", key: "{team.name}",
                                div { class: "team-head",
                                    span { class: "team-label", "{team_label}" }
                                    span { class: "team-period", "{team_period}" }
                                }
                                h3 { class: "team-name", "{team.name}" }
                                p { class: "team-focus", "{team.focus}" }

                                if !team.tech.is_empty() {
                                    TechStrip { items: team.tech }
                                }

                                div { class: "team-products",
                                    for product in team.products {
                                        ProductBlock { key: "{product.name}", product }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn position_meta(position: &Position) -> String {
    let mut parts = vec![position.period_display.to_string()];
    if !position.duration.is_empty() {
        parts.push(position.duration.to_string());
    }
    if !position.employment.is_empty() {
        parts.push(position.employment.to_string());
    }
    if !position.location.is_empty() {
        parts.push(position.location.to_string());
    }
    parts.join(" · ")
}

#[component]
fn ProductBlock(product: &'static Product) -> Element {
    rsx! {
        div { class: "product",
            div { class: "product-head",
                div { class: "product-title-wrap",
                    span { class: "product-label", "Product" }
                    h4 { class: "product-name", "{product.name}" }
                }
                if !product.role.is_empty() {
                    span { class: "product-role", "{product.role}" }
                }
            }

            p { class: "product-intro", "{product.intro}" }

            if !product.contributions.is_empty() {
                ul { class: "product-contributions", "aria-label": "My contribution",
                    for (i, contribution) in product.contributions.iter().enumerate() {
                        li { key: "{i}", "{contribution}" }
                    }
                }
            }

            if !product.tech.is_empty() {
                TechStrip { items: product.tech }
            }
        }
    }
}

/// The single "Tech Stacks/Tools" row shown under a team (baseline) or a product.
#[component]
fn TechStrip(items: &'static [&'static str]) -> Element {
    rsx! {
        dl { class: "toolkit-strip",
            div {
                dt { "Tech Stacks/Tools" }
                dd { "{items.join(\" · \")}" }
            }
        }
    }
}
