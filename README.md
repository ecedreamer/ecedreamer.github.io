# Dipak Niroula — Personal Website

A static personal portfolio built with **Dioxus 0.7** (the latest stable release) and **Rust**,
compiled to WebAssembly, styled with hand-written CSS, and deployed to **GitHub Pages** via
GitHub Actions.

Live URL (after first deploy): <https://ecedreamer.github.io/>

## Design notes

- Editorial style: warm paper background, near-black ink, one rust accent, serif display type
  (Newsreader), sans body (Inter), and monospace metadata (JetBrains Mono).
- Fonts are self-hosted in `public/fonts/`, so the site makes no third-party requests.
- No CSS framework, no animation library, no router — a single page with anchor links.
- Sections: Hero, About + Toolkit, Selected Work, Writing, Experience + Education, Contact.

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
dx serve                      # dev server at http://localhost:8080
dx build --release --platform web
dx bundle --release --platform web   # optional: optimized bundle with wasm-opt, if installed
```

The web build is written to `target/dx/dipak-niroula-portfolio/release/web/public/`. To preview
that exact output locally without the dev server:

```bash
python3 -m http.server 8080 -d target/dx/dipak-niroula-portfolio/release/web/public
```

## Editing content

All content lives in typed Rust data files. You do not need to touch layout or CSS to update the
site.

| File | What it holds |
| --- | --- |
| `src/data/profile.rs` | Name, role, location, email, phone, social links, toolkit rows |
| `src/data/projects.rs` | Selected work entries (title, year, kicker, description, stack, repo link) |
| `src/data/writing.rs` | Article list (title, date, URL) |
| `src/data/experience.rs` | Roles, bullets, tech stacks, education |

Section copy (hero lead, About paragraphs, contact text) lives in the components under
`src/components/`.

## Project structure

```
.github/workflows/deploy.yml   GitHub Pages deployment workflow
Cargo.toml / Cargo.lock        Rust package and locked dependency versions
Dioxus.toml                    Dioxus CLI configuration
index.html                     Custom HTML template (meta tags, Open Graph, favicon)
assets/styles.css              All styles + @font-face rules
assets/profile.jpg             Portrait photo (hashed by the Dioxus asset pipeline)
public/favicon.svg             Monogram favicon
public/fonts/                  Self-hosted woff2 font files
public/robots.txt, sitemap.xml Crawler and sitemap files
src/main.rs                    App entry point and page shell
src/components/                Header, Hero, About, Work, Writing, Experience, Contact, SectionHead
src/data/                      Typed content modules
```

## Deploying to GitHub Pages

This repo includes `.github/workflows/deploy.yml`, which installs Rust + the Dioxus CLI, builds
the site in release mode, and publishes the static output with the official GitHub Pages actions
on every push to `main`.

1. Create a **public** repository named `ecedreamer.github.io` on GitHub (do not add a README,
   `.gitignore`, or license — keep it empty).
2. Push this project to it:

   ```bash
   git remote add origin git@github.com:ecedreamer/ecedreamer.github.io.git
   git push -u origin main
   ```

3. On GitHub, open **Settings → Pages** and set **Build and deployment → Source** to
   **GitHub Actions**.
4. The **Deploy to GitHub Pages** workflow runs on the push (the first Rust + Dioxus build takes a
   few minutes; later runs use the cargo cache). If it ran before Pages was enabled, open the
   **Actions** tab and re-run the workflow.
5. The site is live at <https://ecedreamer.github.io/>.

> Using a different repository name (for example `portfolio`)? Then the site is served from
> `https://ecedreamer.github.io/portfolio/`. Set `base_path = "portfolio"` under `[web.app]` in
> `Dioxus.toml` and prefix the `/fonts/...` URLs in `assets/styles.css` with `/portfolio`.

## Custom domain (`dipakniroula.com.np`)

1. Create `public/CNAME` containing exactly `dipakniroula.com.np`.
2. At your DNS provider, point the apex domain to GitHub Pages with `A` records for
   `185.199.108.153`, `185.199.109.153`, `185.199.110.153`, `185.199.111.153`, and add a `CNAME`
   record for `www` pointing to `ecedreamer.github.io`.
3. On GitHub, go to **Settings → Pages → Custom domain**, enter `dipakniroula.com.np`, save, and
   enable **Enforce HTTPS** once the certificate is issued.
4. Update the `canonical` and `og:url` URLs in `index.html`, and the URLs in `public/robots.txt`
   and `public/sitemap.xml`, to `https://dipakniroula.com.np/`.
