// `Company`, `Team`, `Product`, `Position`, `Highlight`, `Education`, `COMPANIES`
// and `EDUCATION` are generated at build time by `build.rs` from the TOML files
// in `content/experience/` and `content/education.toml`.
include!(concat!(env!("OUT_DIR"), "/experience.rs"));

/// Human-friendly link text: strips the scheme, a leading `www.` and any
/// trailing slash (e.g. `https://www.guardsix.com/` → `guardsix.com`).
pub fn pretty_link(url: &str) -> &str {
    let url = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let url = url.strip_prefix("www.").unwrap_or(url);
    url.trim_end_matches('/')
}
