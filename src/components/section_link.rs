use dioxus::prelude::*;

use crate::paths::{section_href, set_pending_section};
use crate::Route;

/// Link to a section of the home page (Work, Experience, Contact).
///
/// On the home page it is a plain `#section` link so the browser scrolls in place.
/// On other pages it uses the router to go home and asks the home page to scroll
/// to the section once it has rendered. The real `href` still points at the
/// anchored URL, so opening it in a new tab works too.
#[component]
pub fn SectionLink(section: &'static str, label: &'static str, index: &'static str) -> Element {
    let route = use_route::<Route>();
    let navigator = navigator();
    let on_home = matches!(route, Route::Home {});

    if on_home {
        rsx! {
            a { href: "#{section}",
                span { class: "nav-index", "aria-hidden": "true", "{index}" }
                span { class: "nav-label", "{label}" }
            }
        }
    } else {
        let href = section_href(section);
        rsx! {
            a {
                href: "{href}",
                onclick: move |event| {
                    event.prevent_default();
                    set_pending_section(section);
                    navigator.push(Route::Home {});
                },
                span { class: "nav-index", "aria-hidden": "true", "{index}" }
                span { class: "nav-label", "{label}" }
            }
        }
    }
}
