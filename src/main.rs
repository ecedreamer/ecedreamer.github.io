#![allow(unreachable_code)] // false positive from dioxus-router's Routable derive

mod components;
mod data;
mod paths;

use dioxus::prelude::*;

use components::pages::experience::Experience;
use components::pages::home::Home;
use components::pages::not_found::NotFound;
use components::pages::writing_detail::WritingDetail;
use components::pages::writings::Writings;
use components::shell::Shell;

fn main() {
    // Remember an initial hash (e.g. /#work or /experience#guardsix) before the
    // router normalizes the URL, so the target page can scroll to it on mount.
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
        #[route("/experience")]
        Experience {},
        #[route("/:..segments")]
        NotFound { segments: Vec<String> },
}

#[component]
fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
