//! Build script for the writings section.
//!
//! Every `*.md` file in `writings/` becomes a post. The script reads the small
//! YAML-style front matter block, renders the Markdown body to HTML with
//! pulldown-cmark, and writes a generated `posts.rs` into `OUT_DIR` that is
//! compiled into the app as `crate::data::posts::POSTS`.
//!
//! Front matter fields:
//!   title:   required
//!   date:    required, YYYY-MM-DD
//!   summary: optional, shown in lists and at the top of the post
//!   slug:    optional, defaults to the file name
//!   draft:   optional, `true` hides the post from the build
//!
//! `README.md` and files starting with `_` are ignored.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{html, Options, Parser};

struct Post {
    slug: String,
    title: String,
    date: String,
    date_display: String,
    summary: String,
    reading_minutes: u32,
    html: String,
    source: PathBuf,
}

struct FrontMatter {
    title: Option<String>,
    date: Option<String>,
    summary: Option<String>,
    slug: Option<String>,
    draft: bool,
}

fn main() {
    println!("cargo:rerun-if-changed=writings");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let writings_dir = manifest_dir.join("writings");
    let mut posts: Vec<Post> = Vec::new();

    if writings_dir.is_dir() {
        let mut files: Vec<PathBuf> = fs::read_dir(&writings_dir)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", writings_dir.display()))
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("md"))
            .filter(|path| {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                !name.eq_ignore_ascii_case("README.md") && !name.starts_with('_')
            })
            .collect();
        files.sort();

        for path in files {
            println!("cargo:rerun-if-changed={}", path.display());

            let raw = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
            let raw = raw.replace("\r\n", "\n");
            let (front, body) = split_front_matter(&raw).unwrap_or_else(|| {
                panic!(
                    "{}: missing front matter — the file must start with a `---` block",
                    path.display()
                )
            });
            let meta = parse_front_matter(front);

            if meta.draft {
                continue;
            }

            let title = meta.title.unwrap_or_else(|| {
                panic!("{}: missing required front matter field `title`", path.display())
            });
            let date = meta.date.unwrap_or_else(|| {
                panic!(
                    "{}: missing required front matter field `date` (YYYY-MM-DD)",
                    path.display()
                )
            });
            let date_display = format_date(&date, &path);
            let summary = meta.summary.unwrap_or_default();
            let slug = meta
                .slug
                .map(|s| slugify(&s))
                .unwrap_or_else(|| slugify(path.file_stem().and_then(|s| s.to_str()).unwrap_or("")));

            if slug.is_empty() {
                panic!(
                    "{}: could not derive a URL slug from the file name — rename the file using letters, numbers, and hyphens",
                    path.display()
                );
            }

            let mut options = Options::empty();
            options.insert(Options::ENABLE_TABLES);
            options.insert(Options::ENABLE_STRIKETHROUGH);
            options.insert(Options::ENABLE_FOOTNOTES);
            options.insert(Options::ENABLE_TASKLISTS);
            options.insert(Options::ENABLE_SMART_PUNCTUATION);
            let parser = Parser::new_ext(body, options);
            let mut html = String::new();
            html::push_html(&mut html, parser);

            let words = body.split_whitespace().count();
            let reading_minutes = ((words as f64) / 200.0).ceil().max(1.0) as u32;

            posts.push(Post {
                slug,
                title,
                date,
                date_display,
                summary,
                reading_minutes,
                html,
                source: path,
            });
        }
    }

    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.title.cmp(&b.title)));

    for pair in posts.windows(2) {
        if pair[0].slug == pair[1].slug {
            panic!(
                "duplicate post slug `{}` in {} and {}",
                pair[0].slug,
                pair[0].source.display(),
                pair[1].source.display()
            );
        }
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let mut code = String::new();
    code.push_str(
        "#[derive(PartialEq)]\npub struct Post {\n\
         \x20   pub slug: &'static str,\n\
         \x20   pub title: &'static str,\n\
         \x20   pub date: &'static str,\n\
         \x20   pub date_display: &'static str,\n\
         \x20   pub summary: &'static str,\n\
         \x20   pub reading_minutes: u32,\n\
         \x20   pub html: &'static str,\n\
         }\n\n\
         pub const POSTS: &[Post] = &[\n",
    );
    for post in &posts {
        code.push_str(&format!(
            "    Post {{ slug: {:?}, title: {:?}, date: {:?}, date_display: {:?}, summary: {:?}, reading_minutes: {}, html: {:?} }},\n",
            post.slug,
            post.title,
            post.date,
            post.date_display,
            post.summary,
            post.reading_minutes,
            post.html,
        ));
    }
    code.push_str("];\n");

    fs::write(out_dir.join("posts.rs"), code).expect("failed to write generated posts.rs");
}

fn split_front_matter(raw: &str) -> Option<(&str, &str)> {
    let raw = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    let rest = raw.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let front = &rest[..end];
    let after = &rest[end + 4..];
    let after = after.strip_prefix('\n').unwrap_or(after);
    Some((front, after))
}

fn parse_front_matter(front: &str) -> FrontMatter {
    let mut meta = FrontMatter {
        title: None,
        date: None,
        summary: None,
        slug: None,
        draft: false,
    };

    for line in front.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = unquote(value.trim());
        match key.trim().to_ascii_lowercase().as_str() {
            "title" => meta.title = Some(value),
            "date" => meta.date = Some(value),
            "summary" => meta.summary = Some(value),
            "slug" => meta.slug = Some(value),
            "draft" => {
                meta.draft = matches!(value.to_ascii_lowercase().as_str(), "true" | "yes" | "1")
            }
            _ => {}
        }
    }

    meta
}

fn unquote(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    if chars.len() >= 2 {
        let first = chars[0];
        let last = chars[chars.len() - 1];
        if (first == '"' && last == '"') || (first == '\'' && last == '\'') {
            return chars[1..chars.len() - 1].iter().collect();
        }
    }
    value.to_string()
}

fn slugify(input: &str) -> String {
    let mut slug = String::new();
    let mut pending_dash = false;

    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(ch.to_ascii_lowercase());
        } else {
            pending_dash = true;
        }
    }

    slug
}

fn format_date(iso: &str, path: &Path) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];

    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 {
        panic!(
            "{}: `date` must be in YYYY-MM-DD format, got `{iso}`",
            path.display()
        );
    }

    let year: u32 = parts[0]
        .parse()
        .unwrap_or_else(|_| panic!("{}: invalid year in `{iso}`", path.display()));
    let month: usize = parts[1]
        .parse()
        .unwrap_or_else(|_| panic!("{}: invalid month in `{iso}`", path.display()));
    let day: u32 = parts[2]
        .parse()
        .unwrap_or_else(|_| panic!("{}: invalid day in `{iso}`", path.display()));

    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        panic!("{}: invalid date `{iso}`", path.display());
    }

    format!("{} {day}, {year}", MONTHS[month - 1])
}
