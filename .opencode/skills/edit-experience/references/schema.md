# Experience content schema

Source of truth: `build.rs` (raw structs + validation) and `content/experience/_template.toml`.
All files are strict TOML: unknown keys fail the build with the file/line and the allowed fields.

## `content/experience/<slug>.toml`

```toml
name = "Company legal or display name"       # required
short_name = "Company"                        # required — sticky rail / mobile jump bar
kind = "industry"                             # required — industry | teaching | founding
website = "https://example.com"               # optional — must start with http(s)://
location = "City, Country"                    # optional
about = "One or two sentences about the company."   # required

[highlight]                                   # optional — home page preview
scope = "One-sentence summary shown on the home page."   # required if [highlight] exists
focus = ["Main product or system"]            # optional — short product names
tech = ["Rust", "Java"]                       # optional — rendered as one mono line

[[positions]]                                 # required, ≥ 1 — newest shown first automatically
title = "Your job title"                      # required
start = "2024-01"                             # required — see date formats
end = "present"                               # required — "present" | "now" | date
employment = "Full-time"                      # optional
location = "City, Country"                    # optional

[[teams]]                                     # required, ≥ 1 — sorted newest first by start
name = "Team or workstream name"              # required
start = "2024-01"                             # required
end = "present"                               # required
focus = "One sentence: what this team owned." # required
tech = ["Rust", "Java", "Docker"]             # optional team-wide baseline
# tools = [...]                               # NOT valid — merged into tech

  [[teams.products]]                          # required, ≥ 1 per team (keeps file order)
  name = "Product or system name"             # required
  role = "Technical lead"                     # optional — rendered uppercase
  intro = "One or two sentences introducing the product."   # required
  contributions = [                           # required, ≥ 1 non-empty bullet
    "What you owned or built — start with a verb.",
    "A second contribution or outcome.",
  ]
  tech = ["Rust", "Java", "Docker"]           # optional — omit if team-level tech covers it
```

### Date formats

| Input | Display |
| --- | --- |
| `start = "2024-06"`, `end = "present"` | Jun 2024 – Present · 2 yrs 6 mos (as of build month) |
| `start = "2024-6"` | Jun 2024 – … |
| `start = "Jun 2024"` / `"June 2024"` | Jun 2024 – … |
| `start = "2024"`, `end = "2024"` | 2024 – 2024 (no duration) |
| `end = "now"` | same as `"present"` |

Always quote dates. Durations are omitted when the start is year-only or the end is year-only.
Company period = earliest position start → latest position end. `period_short` for the rail is
`2022 – Now` or `2016 – 2022`; single-year spans show once (`2024`).

## `content/education.toml`

```toml
[[education]]
degree = "B.E. Electronics & Communication Engineering"   # required
school = "Cosmos College of Management & Technology, Pokhara University"   # required
start = "2012"      # required, no "present"
end = "2016"        # required
```
Sorted by end date (newest first), then start date.

## `content/toolkit.toml`

```toml
[[categories]]
name = "Languages"                                    # required, unique items across all categories
items = ["Python", "Rust", "Java", "Go", "JavaScript", "C", "C++", "SQL"]
```
Existing categories: Languages · Backend & UI · Data & messaging · Storage · ML & AI ·
Infrastructure & DevOps · Hardware & embedded.

- Home **Toolkit** shows every category and item in `toolkit.toml`.
- `/experience` **Toolkit across roles** shows only items used in `content/experience/*.toml`
  `tech` lists, in `toolkit.toml` order. Items used in a role but missing from `toolkit.toml`
  produce `cargo:warning=content/toolkit.toml: ...` and appear under "Other" until added.
- Duplicate item across categories fails the build.

## Computed outputs (do not hand-maintain)

- Home highlight: newest company (by latest end date) with `[highlight]` becomes the feature;
  all other companies become compact rows linking to `/experience#<slug>`.
- Stats strip: companies count and product count are derived; `13+ years` and `1,000+ developers
  trained` are fixed strings in `src/components/pages/experience.rs`.
- Rail / jump bar: number, `short_name`, `period_short`.
- `/experience#<slug>` scrolls to the company; `#toolkit` and `#education` also exist.
- Static SEO page `experience/index.html` is generated from the build output by
  `scripts/generate_routes.py` (title, description, canonical, JSON-LD) — nothing to edit per
  company there unless the page title/description text should change.

## Common build errors

| Error | Fix |
| --- | --- |
| `unknown field 'contribution', expected one of ...` | Use `contributions = [...]`; remove old `stack`/`tools` keys (use `tech`). |
| `rename the file using only lowercase letters, numbers and hyphens` | Rename e.g. `my_company.toml` → `my-company.toml`. |
| `start/end must be a year (2024), year-month (2024-06), month + year (Jun 2024), or present` | Quote the date and use a supported format. |
| `ends (...) before it starts (...)` | Swap/correct start/end. |
| `needs at least one [[teams.products]] entry` / `contributions needs at least one bullet` | Add the missing block/bullet. |
| `cargo:warning=... toolkit.toml: 'X' is used in an experience file but is not in any category` | Add `"X"` to the right `[[categories]]` items in `toolkit.toml`. |
