# Dipak Niroula — Personal Website

A static personal portfolio built with **Dioxus 0.7** (the latest stable release) and **Rust**,
compiled to WebAssembly, styled with hand-written CSS, and deployed to **GitHub Pages** via
GitHub Actions.

Repository: <https://github.com/ecedreamer/ecedreamer.github.io>
Live URL: <https://dipakniroula.com.np/> (also <https://ecedreamer.github.io/>, which redirects once the custom domain is active)

## Pages

| Route | What it is |
| --- | --- |
| `/` | One-page portfolio: Hero, About + Toolkit, Selected Work, latest Writing, Experience + Education, Contact |
| `/writings` | Writings index: Markdown posts from `writings/`, plus older articles published on LinkedIn |
| `/writings/:slug` | A single post, rendered from `writings/<slug>.md` |
| anything else | The site's own 404 page with links back to Home and Writings |

Routing uses Dioxus Router with browser-history URLs. On GitHub Pages, `404.html` is a copy of
`index.html` (the workflow creates it after building), so deep links like
`/writings/hello` boot the app and render the right page, and any unknown path shows the 404
page. Note that GitHub Pages serves those fallback responses with HTTP status 404; the page
content itself is correct.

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
- `writings/hello.md` is a starter post showing the format and Markdown styling. Edit it or
  delete it once you add your own posts.

## Design notes

- Editorial style: warm paper background, near-black ink, one rust accent, serif display type
  (Newsreader), sans body (Inter), and monospace metadata (JetBrains Mono).
- Sticky masthead header with a monogram lockup; on small screens the navigation collapses into
  an accessible slide-down menu (44px touch targets, closes on navigation, Escape, or backdrop click).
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
that production output with the same 404 fallback GitHub Pages uses:

```bash
OUT=target/dx/dipak-niroula-portfolio/release/web/public
cp "$OUT/index.html" "$OUT/404.html"
python3 -m http.server 8080 -d "$OUT"
```

## Editing content

| File | What it holds |
| --- | --- |
| `writings/*.md` | Blog posts (see "Writing posts" above) |
| `src/data/profile.rs` | Name, role, location, email, phone, social links, toolkit rows |
| `src/data/projects.rs` | Selected work entries (title, year, kicker, description, stack, repo link) |
| `src/data/writing.rs` | Older articles published on LinkedIn (title, date, URL) |
| `src/data/experience.rs` | Roles, bullets, tech stacks, education |

`src/data/posts.rs` does not contain post data itself — it includes the generated `posts.rs` that
`build.rs` writes during compilation. Section copy (hero lead, About paragraphs, contact text)
lives in the components under `src/components/`.

## Project structure

```
.github/workflows/deploy.yml   GitHub Pages deployment workflow
Cargo.toml / Cargo.lock        Rust package and locked dependency versions
Dioxus.toml                    Dioxus CLI configuration
build.rs                       Scans writings/, parses front matter, renders Markdown
index.html                     HTML shell: meta tags, font preloads, render-blocking CSS link, boot shell
writings/                      Markdown posts (one .md file per post)
assets/profile.jpg             Portrait photo (hashed by the Dioxus asset pipeline)
public/styles.css              All styles + @font-face rules (linked statically from index.html)
public/CNAME                   Custom domain (dipakniroula.com.np), copied to the build output
public/favicon.svg             Monogram favicon
public/fonts/                  Self-hosted woff2 font files (referenced relatively from the CSS)
public/robots.txt, sitemap.xml Crawler and sitemap files
src/main.rs                    App entry point and the Route enum
src/paths.rs                   Base-path helper and pending-section scroll state
src/components/                Shell, Header, Footer, SectionLink, page sections, pages/, PostRow
src/data/                      Typed content modules
```

## Deploying to GitHub Pages

The repository is <https://github.com/ecedreamer/ecedreamer.github.io> — a GitHub Pages *user
site* — so the site is served from the domain root at <https://ecedreamer.github.io/>.

`.github/workflows/deploy.yml` installs Rust + the Dioxus CLI, builds the site in release mode,
copies `index.html` to `404.html` for client-side routing, and publishes the static output with
the official GitHub Pages actions on every push to `main`.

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
