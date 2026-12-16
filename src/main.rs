mod components;
mod data;

use dioxus::prelude::*;

use components::about::About;
use components::contact::Contact;
use components::experience::Experience;
use components::header::Header;
use components::hero::Hero;
use components::work::Work;
use components::writing::Writing;

const STYLES: Asset = asset!("/assets/styles.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: STYLES }
        a { class: "skip-link", href: "#content", "Skip to content" }
        Header {}
        main { id: "content",
            Hero {}
            About {}
            Work {}
            Writing {}
            Experience {}
        }
        Contact {}
    }
}
