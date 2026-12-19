use dioxus::prelude::*;

use crate::components::about::About;
use crate::components::contact::Contact;
use crate::components::experience_preview::ExperiencePreview;
use crate::components::hero::Hero;
use crate::components::work::Work;
use crate::components::writing::WritingPreview;
use crate::data::profile;
use crate::paths::{instant_scroll_to, instant_scroll_top, take_pending_section};

#[component]
pub fn Home() -> Element {
    // Scroll to the requested section when arriving from another page (pending
    // section set by SectionLink) or from an anchored URL like /#work. The browser
    // cannot do this itself because the content is rendered after WASM loads.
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

    rsx! {
        document::Title { "{profile::NAME} — Software Engineer & Architect" }

        main { id: "content",
            Hero {}
            About {}
            Work {}
            WritingPreview {}
            ExperiencePreview {}
        }
        Contact {}
    }
}
