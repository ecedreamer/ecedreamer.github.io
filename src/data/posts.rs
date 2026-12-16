// `Post` and `POSTS` are generated at build time by `build.rs` from the
// Markdown files in `writings/`.
include!(concat!(env!("OUT_DIR"), "/posts.rs"));
