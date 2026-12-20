# Dipak Niroula — Personal Website

A static personal portfolio built with **Dioxus 0.7** (the latest stable release) and **Rust**,
compiled to WebAssembly, styled with hand-written CSS, and deployed to **GitHub Pages** via
GitHub Actions.

Repository: <https://github.com/ecedreamer/ecedreamer.github.io>
Live URL: <https://dipakniroula.com.np/> (also <https://ecedreamer.github.io/>, which redirects once the custom domain is active)

## Pages

| Route | What it is |
| --- | --- |
| `/` | One-page portfolio: Hero, About + Toolkit, Selected Work, latest Writing, Experience highlight, Contact |
| `/experience` | Full career detail: companies → teams → products, contributions, Tech Stacks/Tools, toolkit across roles, education |
| `/experience#<slug>` | Deep link that opens `/experience` scrolled to a company (e.g. `/experience#guardsix`) |
| `/writings` | Writings index: Markdown posts from `writings/`, plus older articles published on LinkedIn |
| `/writings/:slug` | A single post, rendered from `writings/<slug>.md` |
| anything else | The site's own 404 page with links back to Home and Writings |

Routing uses Dioxus Router with browser-history URLs. Every route is also written as a real
static HTML file after building (`scripts/generate_routes.py` creates `experience/index.html`,
`writings/index.html` and `writings/<slug>/index.html`), so GitHub Pages serves deep links with
**HTTP 200** and each route has its own `<title>`, meta description, canonical URL, Open Graph /
Twitter tags and JSON-LD (`ProfilePage` for experience, `CollectionPage` for writings,
`BlogPosting` + `BreadcrumbList` for posts). The script also generates `sitemap.xml`, `robots.txt`
and a `noindex` `404.html`, which is served for unknown paths and shows the site's own 404 page.

## Writing posts

Add a Markdown file to `writings/` — that's it. The build script (`build.rs`) scans the folder on
every build, renders each file with `pulldown-cmark`, and compiles the posts into the app.

- **File name → URL:** `writings/writing-async-code-in-python.md` becomes
  `/writings/writing-async-code-in-python`. Use letters, numbers, and hyphens.
- **Front matter:** every post starts with a `---` block:

  ```md
  ---
  title: "Writing Asynchronous Code in Python"
  date: 2024-12-23
  summary: "One or two sentences shown in the writings list and at the top of the post."
  ---

  Your Markdown starts here...
  ```

  | Field | Required | Notes |
  | --- | --- | --- |
  | `title` | yes | Shown in the list, the post header, and the browser tab |
  | `date` | yes | `YYYY-MM-DD`; posts are sorted newest first |
  | `summary` | no | Short description for the list and post header |
  | `slug` | no | Overrides the URL slug derived from the file name |
  | `draft` | no | `true` hides the post from the build |

- **Ignored files:** `writings/README.md` and any file starting with `_`.
- **Supported Markdown:** headings, paragraphs, lists, task lists, blockquotes, links, images,
  tables, footnotes, strikethrough, inline code, and fenced code blocks.
- **Diagrams with Mermaid:** add a fenced block with the `mermaid` language and it renders as an
  SVG diagram (flowcharts, sequence diagrams, timelines, etc.). Mermaid (v13, MIT) is self-hosted
  at `public/vendor/mermaid.min.js` and is only loaded on articles that actually contain a
  diagram. Diagrams use the site palette via CSS custom properties and stay in their natural size
  inside a horizontally scrollable box on small screens. Example:

  ````md
  ```mermaid
  flowchart LR
      A[Spec] --> B[Build] --> C[Verify]
  ```
  ````

- **Figures and images:** put images under `public/writings/<post-slug>/` and reference them with
  standard Markdown, e.g. `![Cover illustration](/writings/ai-software-2026/cover.png)`.
  For diagram captions, add a raw HTML paragraph right below the code block:
  `<p class="figure-caption">Figure 1 — Caption text.</p>`.
- `writings/modern-software-design-development-with-ai-2026-2027.md` is the current post — a
  full-length example with Mermaid diagrams, a cover image, tables and a task list.

## Experience, education & toolkit

All career content lives in TOML files under `content/` and is compiled into the app by `build.rs`
— no Rust changes needed to add or edit a role.

```
content/
  experience/
    _template.toml      commented starter (ignored by the build)
    guardsix.toml       one file per company; file name = URL anchor (#guardsix)
    softwarica.toml
    sarobar.toml
    cosmos.toml
    prixa.toml
    rait.toml
  education.toml        [[education]] entries
  toolkit.toml          [[categories]] used for the home Toolkit and the /experience summary
```

**Company file shape** (copy `_template.toml` to `<company-slug>.toml`):

```toml
name = "Guardsix (formerly Logpoint)"
short_name = "Guardsix"          # shown in the sticky index / jump bar
kind = "industry"                # industry | teaching | founding
website = "https://www.guardsix.com"   # optional
location = "Kathmandu, Nepal"          # optional
about = "One or two sentences about the company."

[highlight]                      # optional — controls the home-page highlight
scope = "One-line summary of your scope."
focus = ["Core SIEM Engine"]     # optional
tech = ["Rust", "Java"]          # optional — one combined Tech Stacks/Tools line

[[positions]]                    # one block per title held (newest shown first)
title = "Senior Software Engineer"
start = "2022-01"                # "2022-01", "2022-1", "Jan 2022", "January 2022" or "2022"
end = "present"                  # "present" / "now", or a date like "2024-09" or "2024"
employment = "Full-time"         # optional
location = "Kathmandu, Nepal"    # optional

[[teams]]                        # one block per team (sorted newest first)
name = "Behavioral Analytics"
start = "2024-06"
end = "present"
focus = "What this team owned."
tech = ["Java", "Rust", "Python", "Lucene Monitor", "ZeroMQ"]  # optional team-wide Tech Stacks/Tools

  [[teams.products]]             # at least one per team
  name = "Behavior Analytics System"
  role = "Technical lead"        # optional
  intro = "One or two sentences introducing the product."
  contributions = [
    "What you owned or built — start with a verb.",
    "A second contribution or outcome.",
  ]
  tech = ["Java", "Rust", "Python", "Lucene Monitor", "ZeroMQ"]  # optional — shown as one Tech Stacks/Tools row
```

Dates are accepted as `"YYYY-MM"` (`"2024-06"`, `"2024-6"`), `"Mon YYYY"` / `"Month YYYY"`
(`"Jun 2024"`, `"June 2024"`), or a bare year (`"2024"`); `end = "present"` (or `"now"`) marks the
current role. Month-precision dates get automatic durations like `2 yrs 7 mos`; bare years are
shown as-is without a duration. Always keep dates in quotes — unquoted `2024-06` is invalid TOML.

Each team or product has a **single** `tech` list (languages, frameworks, and tools together);
it renders as one `TECH STACKS/TOOLS` row. Put `tech` at the team level when every product shares
the same list, or on each product when they differ.

What the build does with these files:

- **Derived values:** `Jan 2022 – Present`, durations like `4 yrs 11 mos`, short rail labels
  (`2022 – Now`), URL anchors, and sort order (companies by end date, teams newest first).
- **Validation with file + field errors:** unknown keys (typos), missing required fields, bad
  dates, end-before-start ranges, empty bullets, invalid file names and duplicate toolkit entries
  stop the build before anything reaches Pages. Example:
  `content/experience/zbad.toml: … unknown field 'contribution', expected one of …`
- **Toolkit across roles:** every `tech` item used in the experience files is collected
  and grouped by `content/toolkit.toml`. Items missing from `toolkit.toml` produce a build warning
  and are listed under "Other" on `/experience`, so nothing silently disappears. The home page
  Toolkit shows every category and item in `toolkit.toml`.
- **Editing workflow:** edit the files in any editor and run `dx build --release --platform web`
  to validate, or edit them directly on GitHub (pencil icon → Commit changes); the Actions
  workflow rebuilds and deploys in a minute or two. Files starting with `_` (like
  `_template.toml`) are ignored.

The starter `content/experience/*.toml` files currently contain placeholder team/product,
contribution and tech details — replace them with the real content.

## Design notes

- Editorial style: warm paper background, near-black ink, one rust accent, serif display type
  (Newsreader), sans body (Inter), and monospace metadata (JetBrains Mono).
- Sticky masthead header with a monogram lockup; on small screens the navigation collapses into
  an accessible slide-down menu (44px touch targets, closes on navigation, Escape, or backdrop click).
- `/experience` is company-wise and timeline-aware: a sticky company rail with scrollspy on
  desktop (≥ 1080px) and a sticky horizontal jump bar below that; each company expands into
  teams, products (with role tag and intro), contribution bullets and one combined
  Tech Stacks/Tools line per product (or per team when it is shared).
- The home page shows an Experience highlight: the current role featured, earlier companies as
  compact rows that jump straight to their section on `/experience`.
- Fonts are self-hosted in `public/fonts/`, so the site makes no third-party requests.
- No flash of unstyled content: `index.html` links `public/styles.css` as a render-blocking
  stylesheet in `<head>`, preloads the four above-the-fold font files, paints the paper background
  inline, and shows a small static masthead boot shell (`#boot`) that disappears as soon as the
  Dioxus app mounts into `#main`. The CI workflow appends a short commit hash to the stylesheet
  URL so CSS updates bypass the Pages cache.
- No CSS framework, no animation library — a small Dioxus app with typed Rust data files.
- Social sharing metadata (Open Graph / Twitter cards) with `public/og-image.png`, plus Person
  JSON-LD in `index.html`.

## Requirements

- Rust (stable) with the WebAssembly target:

  ```bash
  rustup target add wasm32-unknown-unknown
  ```

- The Dioxus CLI (latest release, `0.7.x`):

  ```bash
  curl -sSL https://dioxus.dev/install.sh | bash
  # or: cargo binstall dioxus-cli --force
  # or: cargo install dioxus-cli --locked
  ```

## Local development

```bash
dx serve                      # dev server at http://localhost:8080/ (SPA fallback enabled)
dx build --release --platform web
```

The web build is written to `target/dx/dipak-niroula-portfolio/release/web/public/`. To preview
the exact production output (real static pages per route + custom 404 page):

```bash
OUT=target/dx/dipak-niroula-portfolio/release/web/public
python3 scripts/generate_routes.py "$OUT"
python3 -m http.server 8080 -d "$OUT"
```

`/experience`, `/writings` and `/writings/<slug>` then load as real static pages with HTTP 200,
just like on GitHub Pages.

## Editing content

| File | What it holds |
| --- | --- |
| `writings/*.md` | Blog posts (see "Writing posts" above) |
| `content/experience/*.toml` | Companies → positions → teams → products, contributions, Tech Stacks/Tools |
| `content/education.toml` | Education entries |
| `content/toolkit.toml` | Skill categories & items (home Toolkit + `/experience` "Toolkit across roles") |
| `src/data/profile.rs` | Name, role, location, email, phone, social links |
| `src/data/projects.rs` | Selected work entries (title, year, kicker, description, stack, repo link) |
| `src/data/writing.rs` | Older articles published on LinkedIn (title, date, URL) |

`src/data/posts.rs`, `src/data/experience.rs` and `src/data/toolkit.rs` do not hold data themselves
— they include the files `build.rs` generates during compilation from `writings/` and `content/`.
Section copy (hero lead, About paragraphs, contact text) lives in the components under
`src/components/`.

## Project structure

```
AGENTS.md                      Always-on agent instructions, skill table and non-negotiables
.github/workflows/deploy.yml   GitHub Pages deployment workflow (runs check_skills.py first)
.github/workflows/validate.yml PR validation: sync checks, build, static routes, HTTP statuses
.github/pull_request_template.md PR checklist including docs/skills sync
Cargo.toml / Cargo.lock        Rust package and locked dependency versions
Dioxus.toml                    Dioxus CLI configuration
build.rs                       Compiles/validates writings/ (Markdown) and content/ (TOML)
index.html                     HTML shell: meta tags, font preloads, render-blocking CSS link, boot shell
writings/                      Markdown posts (one .md file per post)
content/experience/*.toml      One file per company (positions, teams, products, contributions, tech)
content/education.toml         Education entries
content/toolkit.toml           Skill categories & items, also drives the experience toolkit summary
assets/profile.jpg             Portrait photo (hashed by the Dioxus asset pipeline)
public/styles.css              All styles + @font-face rules (linked statically from index.html)
public/CNAME                   Custom domain (dipakniroula.com.np), copied to the build output
public/vendor/mermaid.min.js   Self-hosted Mermaid 13 (loaded only on articles with diagrams)
public/writings/<slug>/        Images used by posts (cover art, figures)
public/favicon.svg             Monogram favicon
public/fonts/                  Self-hosted woff2 font files (referenced relatively from the CSS)
public/robots.txt, sitemap.xml Crawler files (regenerated in the build output by the script below)
scripts/generate_routes.py     Writes static HTML per route with SEO metadata + sitemap + 404.html
scripts/check_skills.py        Drift checker: TOML fields, routes, docs, skills, scripts, CI in sync
src/main.rs                    App entry point and the Route enum
src/paths.rs                   Base-path helper, instant-scroll helpers and pending-section scroll state
src/components/                Shell, Header, Footer, SectionLink, CompanySection, ExperiencePreview,
                               page sections, pages/ (Home, Writings, WritingDetail, Experience, NotFound),
                               PostRow, SectionHead
src/data/                      Typed content modules + includes of the generated content
.opencode/skills/              Agent skills: pr-workflow, maintain-skills, verify-site,
                               edit-experience, publish-writing, site-design-system,
                               editorial-style (+ scripts/, references/ per skill)
```

## Keeping docs, skills and scripts in sync

Nothing changes alone. Agent instructions live in `AGENTS.md` and `.opencode/skills/`, and a
change to how the system works must land with matching updates to docs, skills, templates,
scripts, smoke tests and CI in the same pull request.

- **`maintain-skills` skill** (`.opencode/skills/maintain-skills/SKILL.md`) contains the sync map:
  which change (TOML schema, routes, deploy workflow, Mermaid, CSS tokens, scripts, PR process…)
  requires updating which skill/reference/template/README/CI file.
- **`AGENTS.md`** is read automatically by agents and states the non-negotiables (branch + PR
  only, sync docs/skills, run the checks, never invent content facts, editorial design rules).
- **`scripts/check_skills.py`** verifies the mechanical parts: every TOML field in `build.rs` is
  documented in the experience schema, all toolkit categories are documented, every static route
  in `src/main.rs` is generated by `scripts/generate_routes.py` and covered by the smoke test,
  every skill is listed in `AGENTS.md`/`README.md`, referenced paths exist, and the deploy/validate
  workflows contain the expected steps. Run it locally before every PR; it fails with exact file
  references and fix hints.
- **PR template** (`.github/pull_request_template.md`) requires a *Docs, skills & related files*
  section; generated PR bodies include it too.
- **CI**: `.github/workflows/validate.yml` (`Validate PR`) runs `check_skills.py`, the release
  build, route generation and HTTP status checks on every pull request; the deploy workflow also
  runs `check_skills.py` before building.

Run locally:

```bash
python3 scripts/check_skills.py
```

## Deploying to GitHub Pages

The repository is <https://github.com/ecedreamer/ecedreamer.github.io> — a GitHub Pages *user
site* — so the site is served from the domain root at <https://ecedreamer.github.io/>.

`.github/workflows/deploy.yml` installs Rust + the Dioxus CLI, builds the site in release mode,
cache-busts the stylesheet URL, runs `scripts/generate_routes.py` to write a real static HTML page
(and SEO metadata) for every route plus `sitemap.xml` and `404.html`, and publishes the static
output with the official GitHub Pages actions on every push to `main`.

One-time setup on GitHub (after the first push):

1. Open **Settings → Pages** and set **Build and deployment → Source** to **GitHub Actions**.
2. If the **Deploy to GitHub Pages** workflow ran before Pages was enabled, open the **Actions**
   tab and re-run it (the first Rust + Dioxus build takes a few minutes; later runs use the cargo
   cache).
3. The site is live at <https://ecedreamer.github.io/>.

### Serving under a sub-path later

If the repo is ever moved to a project repo (for example `portfolio`, served at
`https://ecedreamer.github.io/portfolio/`), add `base_path = "portfolio"` under `[web.app]` in
`Dioxus.toml`. Assets, router links, section links and the CSS font URLs adapt automatically;
only the stylesheet href (`/styles.css`), the font preload hrefs and favicon href in `index.html`,
plus the canonical/sitemap URLs, need the same prefix.

## Custom domain (`dipakniroula.com.np`)

The repo is configured for the custom domain: `public/CNAME` contains `dipakniroula.com.np` (so it
is copied into the deployed artifact), and `canonical`, `og:url`, `public/robots.txt`, and
`public/sitemap.xml` point at `https://dipakniroula.com.np/`.

DNS records to create at the DNS provider for the domain:

| Type | Name | Value |
| --- | --- | --- |
| A | `@` | `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153` |
| AAAA (optional) | `@` | `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153`, `2606:50c0:8003::153` |
| CNAME | `www` | `ecedreamer.github.io` |

Then on GitHub: **Settings → Pages → Custom domain**, enter `dipakniroula.com.np`, save, and once
the DNS check passes and the certificate is issued, enable **Enforce HTTPS**. After that,
`https://ecedreamer.github.io/` redirects to `https://dipakniroula.com.np/`.
