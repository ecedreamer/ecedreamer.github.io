use dioxus::prelude::*;

use crate::components::header::Header;
use crate::Route;

/// Shared layout for every route: skip link, site header, and the active page.
#[component]
pub fn Shell() -> Element {
    rsx! {
        a { class: "skip-link", href: "#content", "Skip to content" }
        Header {}
        Outlet::<Route> {}
    }
}
