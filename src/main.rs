#![allow(unreachable_code)] // false positive from dioxus-router's Routable derive

mod components;
mod data;
mod paths;

use dioxus::prelude::*;

use components::pages::home::Home;
use components::pages::not_found::NotFound;
use components::pages::writing_detail::WritingDetail;
use components::pages::writings::Writings;
use components::shell::Shell;

const STYLES: Asset = asset!("/assets/styles.css");

fn main() {
    // Remember an initial hash (e.g. /dipakniroulagh/#work) before the router
    // normalizes the URL, so the home page can scroll to that section on mount.
    if let Some(hash) = web_sys::window()
        .and_then(|window| window.location().hash().ok())
        .and_then(|hash| hash.strip_prefix('#').map(str::to_owned))
        .filter(|hash| !hash.is_empty())
    {
        paths::set_pending_section(hash);
    }

    dioxus::launch(App);
}

#[derive(Routable, Clone, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Shell)]
        #[route("/")]
        Home {},
        #[route("/writings")]
        Writings {},
        #[route("/writings/:slug")]
        WritingDetail { slug: String },
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: STYLES }
        Router::<Route> {}
    }
}
