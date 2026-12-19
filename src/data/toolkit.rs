// `ToolkitCategory`, `TOOLKIT` (all curated categories, shown on the home page)
// and `TOOLKIT_USED` (items that appear in the experience files) are generated
// at build time by `build.rs` from `content/toolkit.toml` and `content/experience/*.toml`.
include!(concat!(env!("OUT_DIR"), "/toolkit.rs"));
