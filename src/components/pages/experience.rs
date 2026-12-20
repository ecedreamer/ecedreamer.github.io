use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::Element as DomElement;

use crate::components::company_section::CompanySection;
use crate::components::footer::SiteFooter;
use crate::data::experience::{COMPANIES, EDUCATION};
use crate::data::profile;
use crate::data::toolkit::TOOLKIT_USED;
use crate::paths::{instant_scroll_to, instant_scroll_top, take_pending_section};

type ScrollCleanup = Rc<RefCell<Option<(Closure<dyn FnMut()>, Vec<&'static str>)>>>;

fn slug_for(element: &DomElement) -> Option<&'static str> {
    let slug = element.get_attribute("data-company")?;
    COMPANIES
        .iter()
        .find(|company| company.slug == slug)
        .map(|company| company.slug)
}

/// Which company section is currently under the sticky header?
fn compute_active(sections: &[DomElement]) -> Option<&'static str> {
    let window = web_sys::window()?;
    let first = sections.first()?;
    let viewport_width = window
        .inner_width()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(1440.0);
    let viewport_height = window
        .inner_height()
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(900.0);
    let scroll_y = window.scroll_y().unwrap_or(0.0);
    let doc_height = window
        .document()
        .and_then(|doc| doc.document_element())
        .map(|element| element.scroll_height() as f64)
        .unwrap_or(0.0);
    // Area just below the sticky header (and, below 1080px, the sticky jump bar).
    let offset = if viewport_width < 1080.0 { 176.0 } else { 116.0 };

    let mut current = slug_for(first);
    for section in sections {
        if section.get_bounding_client_rect().top() <= offset {
            current = slug_for(section);
        }
    }
    // At the very bottom of the page, the last company is the active one.
    if viewport_height + scroll_y >= doc_height - 4.0 {
        if let Some(last) = sections.last() {
            current = slug_for(last);
        }
    }
    current
}

#[component]
pub fn Experience() -> Element {
    let mut active = use_signal(|| COMPANIES.first().map(|company| company.slug).unwrap_or(""));
    let active_slug = active();
    let email_href = format!("mailto:{}", profile::EMAIL);

    let product_count: usize = COMPANIES
        .iter()
        .map(|company| {
            company
                .teams
                .iter()
                .map(|team| team.products.len())
                .sum::<usize>()
        })
        .sum();
    let stats: [(String, &'static str); 4] = [
        ("13+".to_string(), "years of experience"),
        (COMPANIES.len().to_string(), "companies"),
        (product_count.to_string(), "products & systems"),
        ("1,000+".to_string(), "developers trained"),
    ];

    // Scroll to the requested company when arriving via /experience#slug or a
    // home-page link; otherwise start at the top.
    use_effect(|| {
        let Some(window) = web_sys::window() else {
            return;
        };
        let target = take_pending_section().or_else(|| {
            window
                .location()
                .hash()
                .ok()
                .and_then(|hash| hash.strip_prefix('#').map(str::to_owned))
                .filter(|hash| !hash.is_empty())
        });
        let element = target.and_then(|id| {
            window
                .document()
                .and_then(|doc| doc.get_element_by_id(&id))
        });
        match element {
            Some(element) => instant_scroll_to(&element),
            None => instant_scroll_top(&window),
        }
    });

    // Scrollspy: highlight the company currently in view in the rail / jump bar.
    let cleanup: ScrollCleanup = use_hook(|| Rc::new(RefCell::new(None)));

    use_drop({
        let cleanup = cleanup.clone();
        move || {
            if let Some(window) = web_sys::window() {
                if let Ok(mut slot) = cleanup.try_borrow_mut() {
                    if let Some((closure, events)) = slot.take() {
                        let func: &js_sys::Function = closure.as_ref().unchecked_ref();
                        for event in events {
                            let _ = window.remove_event_listener_with_callback(event, func);
                        }
                    }
                }
            }
        }
    });

    use_effect(move || {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        let Ok(list) = document.query_selector_all("[data-company]") else {
            return;
        };
        let mut sections: Vec<DomElement> = Vec::new();
        for index in 0..list.length() {
            if let Some(node) = list.item(index) {
                if let Ok(element) = node.dyn_into::<DomElement>() {
                    sections.push(element);
                }
            }
        }
        if sections.is_empty() {
            return;
        }
        if let Some(current) = compute_active(&sections) {
            active.set(current);
        }

        let callback: Closure<dyn FnMut()> = Closure::new(move || {
            if let Some(current) = compute_active(&sections) {
                if *active.peek() != current {
                    active.set(current);
                }
            }
        });
        let func: &js_sys::Function = callback.as_ref().unchecked_ref();
        let _ = window.add_event_listener_with_callback("scroll", func);
        let _ = window.add_event_listener_with_callback("resize", func);
        *cleanup.borrow_mut() = Some((callback, vec!["scroll", "resize"]));
    });

    rsx! {
        document::Title { "Experience — {profile::NAME}" }

        main { id: "content", class: "page experience-page",
            div { class: "container",
                header { class: "page-head experience-head",
                    p { class: "eyebrow",
                        span { class: "eyebrow-dot", "aria-hidden": "true" }
                        "Career"
                    }
                    h1 { class: "page-title",
                        "Experience"
                        span { class: "brand-dot", "aria-hidden": "true", "." }
                    }
                    p { class: "page-lead",
                        "Thirteen years of designing data platforms, leading engineering teams, and teaching — company by company, team by team."
                    }
                }

                div { class: "stats-strip",
                    for (value, label) in stats {
                        div { class: "stat", key: "{label}",
                            span { class: "stat-value", "{value}" }
                            span { class: "stat-label", "{label}" }
                        }
                    }
                }

                div { class: "experience-layout",
                    aside { class: "company-rail", "aria-label": "Companies",
                        p { class: "rail-title", "Companies" }
                        ol { class: "rail-list", role: "list",
                            for (index, company) in COMPANIES.iter().enumerate() {
                                {
                                    let number = format!("{:02}", index + 1);
                                    let is_active = active_slug == company.slug;
                                    let class = if is_active {
                                        "rail-link is-active"
                                    } else {
                                        "rail-link"
                                    };
                                    let current = if is_active { "true" } else { "false" };
                                    rsx! {
                                        li { key: "{company.slug}",
                                            a {
                                                class: "{class}",
                                                href: "#{company.slug}",
                                                "aria-current": current,
                                                span { class: "rail-index", "aria-hidden": "true", "{number}" }
                                                span { class: "rail-body",
                                                    span { class: "rail-name", "{company.short_name}" }
                                                    span { class: "rail-years", "{company.period_short}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        p { class: "rail-foot",
                            "Prefer the short version? "
                            a { class: "text-link", href: "{email_href}", "Email me" }
                        }
                    }

                    div { class: "experience-content",
                        nav { class: "company-jump", "aria-label": "Jump to company",
                            for company in COMPANIES {
                                {
                                    let is_active = active_slug == company.slug;
                                    let class = if is_active { "is-active" } else { "" };
                                    let current = if is_active { "true" } else { "false" };
                                    rsx! {
                                        a {
                                            key: "{company.slug}",
                                            class: "{class}",
                                            href: "#{company.slug}",
                                            "aria-current": current,
                                            "{company.short_name}"
                                        }
                                    }
                                }
                            }
                        }

                        for (index, company) in COMPANIES.iter().enumerate() {
                            CompanySection { key: "{company.slug}", index, company }
                        }

                        if !TOOLKIT_USED.is_empty() {
                            section { class: "experience-toolkit", id: "toolkit", "aria-labelledby": "toolkit-title",
                                header { class: "subhead-row",
                                    h2 { class: "subhead", id: "toolkit-title", "Toolkit across roles" }
                                    span { class: "section-rule", "aria-hidden": "true" }
                                }
                                dl { class: "toolkit-list",
                                    for category in TOOLKIT_USED {
                                        div { class: "toolkit-row", key: "{category.name}",
                                            dt { "{category.name}" }
                                            dd { "{category.items.join(\" · \")}" }
                                        }
                                    }
                                }
                            }
                        }

                        if !EDUCATION.is_empty() {
                            section { class: "experience-education", id: "education", "aria-labelledby": "education-title",
                                header { class: "subhead-row",
                                    h2 { class: "subhead", id: "education-title", "Education" }
                                    span { class: "section-rule", "aria-hidden": "true" }
                                }
                                div { class: "education-list",
                                    for item in EDUCATION {
                                        div { class: "education-item", key: "{item.degree}",
                                            div { class: "role-meta",
                                                span { class: "role-period", "{item.period_display}" }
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
        }

        div { class: "closing", SiteFooter {} }
    }
}
