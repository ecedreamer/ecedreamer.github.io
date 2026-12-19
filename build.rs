//! Build script — turns the content files into typed Rust data embedded in the app.
//!
//! 1. `writings/*.md`      → Markdown posts (front matter + pulldown-cmark) → `posts.rs`
//! 2. `content/experience/*.toml` → companies, positions, teams, products     → `experience.rs`
//! 3. `content/education.toml`    → education entries                        → `experience.rs`
//! 4. `content/toolkit.toml`      → skill categories + items used in roles   → `toolkit.rs`
//!
//! Everything is validated here: schema errors (typos, missing fields), bad dates,
//! empty bullets, duplicate slugs and unknown tech items are reported with
//! the file and section that need fixing, and a broken build never reaches Pages.

use std::collections::{BTreeSet, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use pulldown_cmark::{html, Options, Parser};
use serde::Deserialize;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn main() {
    println!("cargo:rerun-if-changed=writings");
    println!("cargo:rerun-if-changed=content");
    println!("cargo:rerun-if-changed=content/experience");
    println!("cargo:rerun-if-changed=content/education.toml");
    println!("cargo:rerun-if-changed=content/toolkit.toml");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let now = current_year_month();

    generate_posts(&manifest_dir, &out_dir);
    let used_tech = generate_experience(&manifest_dir, &out_dir, now);
    generate_toolkit(&manifest_dir, &out_dir, &used_tech);
}

// ============================================================================
// Writings (Markdown)
// ============================================================================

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

fn generate_posts(manifest_dir: &Path, out_dir: &Path) {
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
                panic!("{}: missing required front matter field `date` (YYYY-MM-DD)", path.display())
            });
            let date_display = format_article_date(&date, &path);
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
            post.slug, post.title, post.date, post.date_display, post.summary, post.reading_minutes, post.html,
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
            "draft" => meta.draft = matches!(value.to_ascii_lowercase().as_str(), "true" | "yes" | "1"),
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

fn format_article_date(iso: &str, path: &Path) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 {
        panic!("{}: `date` must be in YYYY-MM-DD format, got `{iso}`", path.display());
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

// ============================================================================
// Experience (content/experience/*.toml + content/education.toml)
// ============================================================================

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompanyFile {
    name: String,
    short_name: String,
    kind: String,
    #[serde(default)]
    website: String,
    #[serde(default)]
    location: String,
    about: String,
    #[serde(default)]
    highlight: Option<HighlightFile>,
    positions: Vec<PositionFile>,
    teams: Vec<TeamFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HighlightFile {
    scope: String,
    #[serde(default)]
    focus: Vec<String>,
    #[serde(default)]
    tech: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PositionFile {
    title: String,
    start: String,
    end: String,
    #[serde(default)]
    employment: String,
    #[serde(default)]
    location: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TeamFile {
    name: String,
    start: String,
    end: String,
    focus: String,
    #[serde(default)]
    tech: Vec<String>,
    products: Vec<ProductFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProductFile {
    name: String,
    #[serde(default)]
    role: String,
    intro: String,
    contributions: Vec<String>,
    #[serde(default)]
    tech: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EducationFile {
    education: Vec<EducationEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EducationEntry {
    degree: String,
    school: String,
    start: String,
    end: String,
}

struct OutHighlight {
    scope: String,
    focus: Vec<String>,
    tech: Vec<String>,
}

struct OutPosition {
    title: String,
    period_display: String,
    duration: String,
    employment: String,
    location: String,
    start_key: i32,
}

struct OutProduct {
    name: String,
    role: String,
    intro: String,
    contributions: Vec<String>,
    tech: Vec<String>,
}

struct OutTeam {
    name: String,
    period_display: String,
    duration: String,
    focus: String,
    tech: Vec<String>,
    products: Vec<OutProduct>,
    start_key: i32,
    end_key: i32,
}

struct OutCompany {
    slug: String,
    name: String,
    short_name: String,
    kind: String,
    website: String,
    location: String,
    about: String,
    period_display: String,
    period_short: String,
    duration: String,
    positions: Vec<OutPosition>,
    highlight: Option<OutHighlight>,
    teams: Vec<OutTeam>,
    end_key: i32,
    start_key: i32,
}

struct OutEducation {
    degree: String,
    school: String,
    period_display: String,
    start_key: i32,
    end_key: i32,
}

#[derive(Clone, Copy, Debug)]
struct DatePoint {
    year: i32,
    month: Option<u32>,
    present: bool,
}

fn parse_date(raw: &str, path: &Path, field: &str, allow_present: bool) -> DatePoint {
    let text = raw.trim();
    if text.eq_ignore_ascii_case("present") || text.eq_ignore_ascii_case("now") {
        if allow_present {
            return DatePoint { year: 0, month: None, present: true };
        }
        panic!("{}: `{field}` cannot be `present`", path.display());
    }

    // Year only: "2024"
    if text.len() == 4 && text.bytes().all(|b| b.is_ascii_digit()) {
        let year: i32 = text.parse().unwrap_or_else(|_| {
            panic!("{}: `{field}` has an invalid year in `{raw}`", path.display())
        });
        if !(1970..=2100).contains(&year) {
            panic!("{}: `{field}` year is out of range in `{raw}`", path.display());
        }
        return DatePoint { year, month: None, present: false };
    }

    // Year and month: "2024-06" or "2024-6"
    let dash_parts: Vec<&str> = text.split('-').collect();
    if dash_parts.len() == 2
        && dash_parts[0].len() == 4
        && dash_parts[0].bytes().all(|b| b.is_ascii_digit())
        && (1..=2).contains(&dash_parts[1].len())
        && dash_parts[1].bytes().all(|b| b.is_ascii_digit())
    {
        let year: i32 = dash_parts[0].parse().unwrap_or_else(|_| {
            panic!("{}: `{field}` has an invalid year in `{raw}`", path.display())
        });
        let month: u32 = dash_parts[1].parse().unwrap_or_else(|_| {
            panic!("{}: `{field}` has an invalid month in `{raw}`", path.display())
        });
        if !(1970..=2100).contains(&year) {
            panic!("{}: `{field}` year is out of range in `{raw}`", path.display());
        }
        if !(1..=12).contains(&month) {
            panic!("{}: `{field}` month must be between 01 and 12 in `{raw}`", path.display());
        }
        return DatePoint { year, month: Some(month), present: false };
    }

    // Month name and year: "Jun 2024", "June 2024", "Jun, 2024"
    let cleaned = text.replace(',', " ");
    let tokens: Vec<&str> = cleaned.split_whitespace().collect();
    if tokens.len() == 2 && tokens[1].len() == 4 && tokens[1].bytes().all(|b| b.is_ascii_digit()) {
        if let Some(month) = month_from_name(&tokens[0].to_ascii_lowercase()) {
            let year: i32 = tokens[1].parse().unwrap_or_else(|_| {
                panic!("{}: `{field}` has an invalid year in `{raw}`", path.display())
            });
            if !(1970..=2100).contains(&year) {
                panic!("{}: `{field}` year is out of range in `{raw}`", path.display());
            }
            return DatePoint { year, month: Some(month), present: false };
        }
    }

    panic!(
        "{}: `{field}` must be a year (2024), year-month (2024-06), month + year (Jun 2024), or `present` — got `{raw}`",
        path.display()
    );
}

fn month_from_name(name: &str) -> Option<u32> {
    let names: [(&str, &str, u32); 12] = [
        ("jan", "january", 1),
        ("feb", "february", 2),
        ("mar", "march", 3),
        ("apr", "april", 4),
        ("may", "may", 5),
        ("jun", "june", 6),
        ("jul", "july", 7),
        ("aug", "august", 8),
        ("sep", "september", 9),
        ("oct", "october", 10),
        ("nov", "november", 11),
        ("dec", "december", 12),
    ];
    for (short, full, number) in names {
        if name == short || name == full || (number == 9 && name == "sept") {
            return Some(number);
        }
    }
    None
}

fn month_key(point: DatePoint) -> i32 {
    point.year * 12 + point.month.unwrap_or(1) as i32 - 1
}

fn end_key(point: DatePoint, now: (i32, u32)) -> i32 {
    if point.present {
        now.0 * 12 + now.1 as i32 - 1
    } else {
        month_key(point)
    }
}

fn format_point(point: DatePoint) -> String {
    if point.present {
        "Present".to_string()
    } else if let Some(month) = point.month {
        format!("{} {}", MONTHS[(month - 1) as usize], point.year)
    } else {
        point.year.to_string()
    }
}

fn period_display(start: DatePoint, end: DatePoint) -> String {
    format!("{} – {}", format_point(start), format_point(end))
}

fn period_short(start: DatePoint, end: DatePoint) -> String {
    let start_year = start.year.to_string();
    let end_text = if end.present { "Now".to_string() } else { end.year.to_string() };
    if start_year == end_text {
        start_year
    } else {
        format!("{start_year} – {end_text}")
    }
}

fn duration_text(start: DatePoint, end: DatePoint, now: (i32, u32)) -> String {
    let Some(start_month) = start.month else {
        return String::new();
    };
    if !end.present && end.month.is_none() {
        return String::new();
    }
    let start_index = start.year * 12 + start_month as i32 - 1;
    let end_index = end_key(end, now);
    let diff = (end_index - start_index).max(0);
    if diff == 0 {
        return "< 1 mo".to_string();
    }
    let years = diff / 12;
    let months = diff % 12;
    let mut parts = Vec::new();
    if years > 0 {
        parts.push(format!("{years} {}", if years == 1 { "yr" } else { "yrs" }));
    }
    if months > 0 {
        parts.push(format!("{months} {}", if months == 1 { "mo" } else { "mos" }));
    }
    parts.join(" ")
}

fn current_year_month() -> (i32, u32) {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let z = (seconds / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as i64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    (year as i32, month as u32)
}

fn require_text(path: &Path, field: &str, value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        panic!("{}: `{field}` must not be empty", path.display());
    }
    trimmed.to_string()
}

fn clean_list(path: &Path, field: &str, items: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            panic!("{}: `{field}[{i}]` must not be empty", path.display());
        }
        if !out.iter().any(|existing| existing == trimmed) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn validate_range(path: &Path, field: &str, start: DatePoint, end: DatePoint, now: (i32, u32)) {
    if !end.present && month_key(end) < month_key(start) {
        panic!(
            "{}: `{field}` ends ({}) before it starts ({})",
            path.display(),
            format_point(end),
            format_point(start)
        );
    }
    let _ = now;
}

fn load_company(path: &Path, slug: &str, now: (i32, u32), used: &mut BTreeSet<String>) -> OutCompany {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    let raw: CompanyFile = toml::from_str(&text)
        .unwrap_or_else(|e| panic!("{}: invalid company file:\n{e}", path.display()));

    let name = require_text(path, "name", &raw.name);
    let short_name = require_text(path, "short_name", &raw.short_name);
    let about = require_text(path, "about", &raw.about);
    let kind = match raw.kind.trim().to_ascii_lowercase().as_str() {
        "industry" => "Industry",
        "teaching" => "Teaching",
        "founding" => "Founding",
        other => panic!(
            "{}: `kind` must be one of `industry`, `teaching`, `founding` — got `{other}`",
            path.display()
        ),
    }
    .to_string();
    let website = raw.website.trim().to_string();
    if !website.is_empty() && !website.starts_with("http://") && !website.starts_with("https://") {
        panic!("{}: `website` must start with http:// or https://", path.display());
    }

    if raw.positions.is_empty() {
        panic!("{}: add at least one [[positions]] entry", path.display());
    }
    let mut positions = Vec::new();
    for (i, position) in raw.positions.iter().enumerate() {
        let field = format!("positions[{i}]");
        let title = require_text(path, &format!("{field}.title"), &position.title);
        let start = parse_date(&position.start, path, &format!("{field}.start"), false);
        let end = parse_date(&position.end, path, &format!("{field}.end"), true);
        validate_range(path, &field, start, end, now);
        positions.push(OutPosition {
            title,
            period_display: period_display(start, end),
            duration: duration_text(start, end, now),
            employment: position.employment.trim().to_string(),
            location: position.location.trim().to_string(),
            start_key: month_key(start),
        });
    }
    positions.sort_by(|a, b| b.start_key.cmp(&a.start_key));

    let first_start = parse_date(&raw.positions[0].start, path, "positions[0].start", false);
    let first_end = parse_date(&raw.positions[0].end, path, "positions[0].end", true);
    let mut company_start = first_start;
    let mut company_end = first_end;
    for position in &raw.positions {
        let start = parse_date(&position.start, path, "positions.start", false);
        let end = parse_date(&position.end, path, "positions.end", true);
        if month_key(start) < month_key(company_start) {
            company_start = start;
        }
        if end_key(end, now) > end_key(company_end, now) {
            company_end = end;
        }
    }
    let _ = first_start;

    if raw.teams.is_empty() {
        panic!("{}: add at least one [[teams]] entry", path.display());
    }
    let mut teams = Vec::new();
    for (ti, team) in raw.teams.iter().enumerate() {
        let field = format!("teams[{ti}]");
        let team_name = require_text(path, &format!("{field}.name"), &team.name);
        let team_focus = require_text(path, &format!("{field}.focus"), &team.focus);
        let team_start = parse_date(&team.start, path, &format!("{field}.start"), false);
        let team_end = parse_date(&team.end, path, &format!("{field}.end"), true);
        validate_range(path, &field, team_start, team_end, now);
        let team_tech = clean_list(path, &format!("{field}.tech"), &team.tech);
        for item in &team_tech {
            used.insert(item.clone());
        }

        if team.products.is_empty() {
            panic!("{}: `{field}` needs at least one [[teams.products]] entry", path.display());
        }
        let mut products = Vec::new();
        for (pi, product) in team.products.iter().enumerate() {
            let pfield = format!("{field}.products[{pi}]");
            let pname = require_text(path, &format!("{pfield}.name"), &product.name);
            let intro = require_text(path, &format!("{pfield}.intro"), &product.intro);
            if product.contributions.is_empty() {
                panic!("{}: `{pfield}.contributions` needs at least one bullet", path.display());
            }
            let contributions = clean_list(path, &format!("{pfield}.contributions"), &product.contributions);
            let tech = clean_list(path, &format!("{pfield}.tech"), &product.tech);
            for item in &tech {
                used.insert(item.clone());
            }
            products.push(OutProduct {
                name: pname,
                role: product.role.trim().to_string(),
                intro,
                contributions,
                tech,
            });
        }

        teams.push(OutTeam {
            name: team_name,
            period_display: period_display(team_start, team_end),
            duration: duration_text(team_start, team_end, now),
            focus: team_focus,
            tech: team_tech,
            products,
            start_key: month_key(team_start),
            end_key: end_key(team_end, now),
        });
    }
    teams.sort_by(|a, b| b.start_key.cmp(&a.start_key).then_with(|| b.end_key.cmp(&a.end_key)));

    let highlight = match &raw.highlight {
        Some(h) => {
            let scope = require_text(path, "highlight.scope", &h.scope);
            let focus = clean_list(path, "highlight.focus", &h.focus);
            let tech = clean_list(path, "highlight.tech", &h.tech);
            Some(OutHighlight { scope, focus, tech })
        }
        None => None,
    };

    OutCompany {
        slug: slug.to_string(),
        name,
        short_name,
        kind,
        website,
        location: raw.location.trim().to_string(),
        about,
        period_display: period_display(company_start, company_end),
        period_short: period_short(company_start, company_end),
        duration: duration_text(company_start, company_end, now),
        positions,
        highlight,
        teams,
        end_key: end_key(company_end, now),
        start_key: month_key(company_start),
    }
}

fn load_education(path: &Path, now: (i32, u32)) -> Vec<OutEducation> {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    let raw: EducationFile = toml::from_str(&text)
        .unwrap_or_else(|e| panic!("{}: invalid education file:\n{e}", path.display()));
    if raw.education.is_empty() {
        panic!("{}: add at least one [[education]] entry", path.display());
    }
    let mut entries = Vec::new();
    for (i, entry) in raw.education.iter().enumerate() {
        let field = format!("education[{i}]");
        let degree = require_text(path, &format!("{field}.degree"), &entry.degree);
        let school = require_text(path, &format!("{field}.school"), &entry.school);
        let start = parse_date(&entry.start, path, &format!("{field}.start"), false);
        let end = parse_date(&entry.end, path, &format!("{field}.end"), false);
        validate_range(path, &field, start, end, now);
        entries.push(OutEducation {
            degree,
            school,
            period_display: period_display(start, end),
            start_key: month_key(start),
            end_key: month_key(end),
        });
    }
    entries.sort_by(|a, b| b.end_key.cmp(&a.end_key).then_with(|| b.start_key.cmp(&a.start_key)));
    entries
}

fn str_slice(items: &[String]) -> String {
    let inner: Vec<String> = items.iter().map(|s| format!("{s:?}")).collect();
    format!("&[{}]", inner.join(", "))
}

fn generate_experience(manifest_dir: &Path, out_dir: &Path, now: (i32, u32)) -> BTreeSet<String> {
    let experience_dir = manifest_dir.join("content/experience");
    let mut used: BTreeSet<String> = BTreeSet::new();
    let mut companies: Vec<OutCompany> = Vec::new();

    if experience_dir.is_dir() {
        let mut files: Vec<PathBuf> = fs::read_dir(&experience_dir)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", experience_dir.display()))
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("toml"))
            .filter(|path| {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                !name.starts_with('_')
            })
            .collect();
        files.sort();

        for path in files {
            println!("cargo:rerun-if-changed={}", path.display());
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let slug = slugify(stem);
            if slug.is_empty() || slug != stem {
                panic!(
                    "{}: rename the file using only lowercase letters, numbers and hyphens (the file name becomes the URL anchor)",
                    path.display()
                );
            }
            companies.push(load_company(&path, &slug, now, &mut used));
        }
    }

    if companies.is_empty() {
        panic!("content/experience: no company files found — add at least one <slug>.toml file");
    }

    companies.sort_by(|a, b| b.end_key.cmp(&a.end_key).then_with(|| b.start_key.cmp(&a.start_key)));

    let education_path = manifest_dir.join("content/education.toml");
    let education = if education_path.is_file() {
        println!("cargo:rerun-if-changed={}", education_path.display());
        load_education(&education_path, now)
    } else {
        Vec::new()
    };

    let mut code = String::new();
    code.push_str(
        "#[derive(PartialEq)]\npub struct Highlight {\n\
         \x20   pub scope: &'static str,\n\
         \x20   pub focus: &'static [&'static str],\n\
         \x20   pub tech: &'static [&'static str],\n\
         }\n\n\
         #[derive(PartialEq)]\npub struct Position {\n\
         \x20   pub title: &'static str,\n\
         \x20   pub period_display: &'static str,\n\
         \x20   pub duration: &'static str,\n\
         \x20   pub employment: &'static str,\n\
         \x20   pub location: &'static str,\n\
         }\n\n\
         #[derive(PartialEq)]\npub struct Product {\n\
         \x20   pub name: &'static str,\n\
         \x20   pub role: &'static str,\n\
         \x20   pub intro: &'static str,\n\
         \x20   pub contributions: &'static [&'static str],\n\
         \x20   pub tech: &'static [&'static str],\n\
         }\n\n\
         #[derive(PartialEq)]\npub struct Team {\n\
         \x20   pub name: &'static str,\n\
         \x20   pub period_display: &'static str,\n\
         \x20   pub duration: &'static str,\n\
         \x20   pub focus: &'static str,\n\
         \x20   pub tech: &'static [&'static str],\n\
         \x20   pub products: &'static [Product],\n\
         }\n\n\
         #[derive(PartialEq)]\npub struct Company {\n\
         \x20   pub slug: &'static str,\n\
         \x20   pub name: &'static str,\n\
         \x20   pub short_name: &'static str,\n\
         \x20   pub kind: &'static str,\n\
         \x20   pub website: &'static str,\n\
         \x20   pub location: &'static str,\n\
         \x20   pub about: &'static str,\n\
         \x20   pub period_display: &'static str,\n\
         \x20   pub period_short: &'static str,\n\
         \x20   pub duration: &'static str,\n\
         \x20   pub positions: &'static [Position],\n\
         \x20   pub highlight: Option<Highlight>,\n\
         \x20   pub teams: &'static [Team],\n\
         }\n\n\
         #[derive(PartialEq)]\npub struct Education {\n\
         \x20   pub degree: &'static str,\n\
         \x20   pub school: &'static str,\n\
         \x20   pub period_display: &'static str,\n\
         }\n\n\
         pub const COMPANIES: &[Company] = &[\n",
    );

    for company in &companies {
        code.push_str("    Company {\n");
        code.push_str(&format!("        slug: {:?},\n", company.slug));
        code.push_str(&format!("        name: {:?},\n", company.name));
        code.push_str(&format!("        short_name: {:?},\n", company.short_name));
        code.push_str(&format!("        kind: {:?},\n", company.kind));
        code.push_str(&format!("        website: {:?},\n", company.website));
        code.push_str(&format!("        location: {:?},\n", company.location));
        code.push_str(&format!("        about: {:?},\n", company.about));
        code.push_str(&format!("        period_display: {:?},\n", company.period_display));
        code.push_str(&format!("        period_short: {:?},\n", company.period_short));
        code.push_str(&format!("        duration: {:?},\n", company.duration));
        code.push_str("        positions: &[\n");
        for position in &company.positions {
            code.push_str(&format!(
                "            Position {{ title: {:?}, period_display: {:?}, duration: {:?}, employment: {:?}, location: {:?} }},\n",
                position.title, position.period_display, position.duration, position.employment, position.location
            ));
        }
        code.push_str("        ],\n");
        match &company.highlight {
            Some(h) => {
                code.push_str(&format!(
                    "        highlight: Some(Highlight {{ scope: {:?}, focus: {}, tech: {} }}),\n",
                    h.scope,
                    str_slice(&h.focus),
                    str_slice(&h.tech)
                ));
            }
            None => code.push_str("        highlight: None,\n"),
        }
        code.push_str("        teams: &[\n");
        for team in &company.teams {
            code.push_str("            Team {\n");
            code.push_str(&format!("                name: {:?},\n", team.name));
            code.push_str(&format!("                period_display: {:?},\n", team.period_display));
            code.push_str(&format!("                duration: {:?},\n", team.duration));
            code.push_str(&format!("                focus: {:?},\n", team.focus));
            code.push_str(&format!("                tech: {},\n", str_slice(&team.tech)));
            code.push_str("                products: &[\n");
            for product in &team.products {
                code.push_str(&format!(
                    "                    Product {{ name: {:?}, role: {:?}, intro: {:?}, contributions: {}, tech: {} }},\n",
                    product.name,
                    product.role,
                    product.intro,
                    str_slice(&product.contributions),
                    str_slice(&product.tech),
                ));
            }
            code.push_str("                ],\n");
            code.push_str("            },\n");
        }
        code.push_str("        ],\n");
        code.push_str("    },\n");
    }
    code.push_str("];\n\n");

    code.push_str("pub const EDUCATION: &[Education] = &[\n");
    for entry in &education {
        code.push_str(&format!(
            "    Education {{ degree: {:?}, school: {:?}, period_display: {:?} }},\n",
            entry.degree, entry.school, entry.period_display
        ));
    }
    code.push_str("];\n");

    fs::write(out_dir.join("experience.rs"), code).expect("failed to write generated experience.rs");
    used
}

// ============================================================================
// Toolkit (content/toolkit.toml)
// ============================================================================

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ToolkitFile {
    categories: Vec<CategoryFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CategoryFile {
    name: String,
    items: Vec<String>,
}

fn generate_toolkit(manifest_dir: &Path, out_dir: &Path, used: &BTreeSet<String>) {
    let path = manifest_dir.join("content/toolkit.toml");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    let raw: ToolkitFile = toml::from_str(&text)
        .unwrap_or_else(|e| panic!("{}: invalid toolkit file:\n{e}", path.display()));
    if raw.categories.is_empty() {
        panic!("{}: add at least one [[categories]] entry", path.display());
    }

    let mut seen: HashSet<String> = HashSet::new();
    let mut categories: Vec<(String, Vec<String>)> = Vec::new();
    for (i, category) in raw.categories.iter().enumerate() {
        let name = require_text(&path, &format!("categories[{i}].name"), &category.name);
        let items = clean_list(&path, &format!("categories[{i}].items"), &category.items);
        if items.is_empty() {
            panic!("{}: `categories[{i}].items` must not be empty", path.display());
        }
        for item in &items {
            if !seen.insert(item.clone()) {
                panic!("{}: `{item}` is listed in more than one category", path.display());
            }
        }
        categories.push((name, items));
    }

    // Toolkit across roles: only items that appear in the experience files,
    // keeping the category order above.
    let mut used_categories: Vec<(String, Vec<String>)> = Vec::new();
    let mut known: HashSet<String> = HashSet::new();
    for (name, items) in &categories {
        for item in items {
            known.insert(item.clone());
        }
        let present: Vec<String> = items.iter().filter(|item| used.contains(*item)).cloned().collect();
        if !present.is_empty() {
            used_categories.push((name.clone(), present));
        }
    }

    let mut unknown: Vec<String> = used.iter().filter(|item| !known.contains(*item)).cloned().collect();
    if !unknown.is_empty() {
        for item in &unknown {
            println!(
                "cargo:warning=content/toolkit.toml: `{item}` is used in an experience file but is not in any category — add it under the right category (shown as \"Other\" meanwhile)"
            );
        }
        unknown.sort();
        used_categories.push(("Other".to_string(), unknown));
    }

    let mut code = String::new();
    code.push_str(
        "#[derive(PartialEq)]\npub struct ToolkitCategory {\n\
         \x20   pub name: &'static str,\n\
         \x20   pub items: &'static [&'static str],\n\
         }\n\n",
    );
    code.push_str("pub const TOOLKIT: &[ToolkitCategory] = &[\n");
    for (name, items) in &categories {
        code.push_str(&format!(
            "    ToolkitCategory {{ name: {:?}, items: {} }},\n",
            name,
            str_slice(items)
        ));
    }
    code.push_str("];\n\n");

    code.push_str("pub const TOOLKIT_USED: &[ToolkitCategory] = &[\n");
    for (name, items) in &used_categories {
        code.push_str(&format!(
            "    ToolkitCategory {{ name: {:?}, items: {} }},\n",
            name,
            str_slice(items)
        ));
    }
    code.push_str("];\n");

    fs::write(out_dir.join("toolkit.rs"), code).expect("failed to write generated toolkit.rs");
}
