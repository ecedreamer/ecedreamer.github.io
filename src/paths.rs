use std::sync::Mutex;

/// The site's base path with a leading slash and no trailing slash, for example
/// `"/dipakniroulagh"`. Empty when the site is served from the domain root.
///
/// Release builds get the value from the Dioxus CLI (it passes `DIOXUS_ASSET_ROOT`
/// to rustc from `[web.app] base_path`). Debug builds fall back to the meta tag
/// `dx serve` injects into the page.
pub fn base_path() -> String {
    if let Some(built) = option_env!("DIOXUS_ASSET_ROOT") {
        let trimmed = built.trim_matches('/');
        if !trimmed.is_empty() {
            return format!("/{trimmed}");
        }
    }

    if let Some(content) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.query_selector("meta[name='DIOXUS_ASSET_ROOT']").ok().flatten())
        .and_then(|meta| meta.get_attribute("content"))
    {
        let trimmed = content.trim_matches('/');
        if !trimmed.is_empty() {
            return format!("/{trimmed}");
        }
    }

    String::new()
}

/// Link to a section on the home page, e.g. `section_href("work")` ->
/// `"/dipakniroulagh/#work"`.
pub fn section_href(section: &str) -> String {
    format!("{}/#{section}", base_path())
}

/// Home-page section (e.g. `"work"`) to scroll to once the home page has rendered.
/// Set when a section link is clicked from another page, or when the site is
/// opened directly at a URL with a hash like `/dipakniroulagh/#work`.
static PENDING_SECTION: Mutex<Option<String>> = Mutex::new(None);

pub fn set_pending_section(section: impl Into<String>) {
    if let Ok(mut pending) = PENDING_SECTION.lock() {
        *pending = Some(section.into());
    }
}

pub fn take_pending_section() -> Option<String> {
    PENDING_SECTION.lock().ok().and_then(|mut pending| pending.take())
}
