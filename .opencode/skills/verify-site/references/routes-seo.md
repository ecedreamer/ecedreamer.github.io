# Routes, static HTML and SEO

## How routes work

- Client-side router: `src/main.rs` `Route` enum (`/`, `/experience`, `/writings`,
  `/writings/:slug`, catch-all `NotFound`).
- Build output: `dx build --release --platform web` → `target/dx/dipak-niroula-portfolio/release/web/public/`
  containing `index.html` (shell), hashed JS/WASM assets, CSS, fonts and copied `public/` files.
- **Static route step**: `scripts/generate_routes.py <out-dir>` copies the built `index.html`
  into real files so GitHub Pages answers with HTTP 200 and crawlers see per-page metadata:
  - `$OUT/experience/index.html` — title `Experience — Dipak Niroula`, description, canonical
    `/experience`, OG/Twitter tags, JSON-LD `ProfilePage`
  - `$OUT/writings/index.html` — title `Writings — Dipak Niroula`, description, canonical
    `/writings`, JSON-LD `CollectionPage`
  - `$OUT/writings/<slug>/index.html` for each non-draft `writings/*.md` — title, summary as
    description, canonical, `og:type=article`, first body image as `og:image` (fallback
    `/og-image.png`), `article:published_time`, JSON-LD `BlogPosting` + `BreadcrumbList`
  - `404.html` — copy of the shell without canonical, with `<meta name="robots" content="noindex, follow">`
  - `sitemap.xml` — `/`, `/experience`, `/writings`, every post (with `lastmod`)
  - `robots.txt` — `Allow: /` + `Sitemap: …/sitemap.xml`
- The Dioxus WASM app still boots on every route and renders the interactive UI; the static file
  only carries the shell + metadata (plus a branded boot shell visible until WASM mounts).
- Deploy workflow `.github/workflows/deploy.yml` runs after `dx build`:
  `sed -i 's|href="/styles.css"|href="/styles.css?v=${GITHUB_SHA::7}"|' index.html`, then
  `python3 scripts/generate_routes.py "$OUT"`, then uploads the output directory to Pages.

## Why this exists (Google Search Console)

Without `experience/index.html`, `/experience` was answered by `404.html` with **HTTP 404**. Even
though the JS app rendered the page in a browser, crawlers treat the 404 status as not found
(`Page fetch: Failed: Not found (404)`). Never remove the generator step or delete a route's
directory without adding a new one.

## Adding or renaming a route

1. Add the `Route` variant + page component in `src/main.rs` / `src/components/pages/`.
2. Add navigation links (`src/components/header.rs`, home sections, etc.).
3. In `scripts/generate_routes.py`:
   - add a `build_page(...)` block for the new route and `write("/route", page)`;
   - add the URL to the `urls` list for `sitemap.xml` (priority/changefreq);
   - add JSON-LD if useful.
4. Update `verify-site/scripts/smoke.cjs` `routes` list with the new path + expected selector.
5. If the route replaces/renames an old one that was indexed, consider keeping a static redirect
   page (`<meta http-equiv="refresh">` + canonical) or accept the 404 and update links.
6. Update README route table and `.opencode/skills/verify-site/references/routes-seo.md` if the
   route set changes.

## Post-deploy SEO checklist (after merge)

```bash
# Static HTML status + metadata (no JS needed)
for u in / /experience /writings /writings/<slug> /does-not-exist; do
  printf "%-4s %s\n" "$(curl -s -o /dev/null -m 10 -w '%{http_code}' "https://dipakniroula.com.np$u")" "$u"
done
curl -s https://dipakniroula.com.np/experience | grep -o -E '<title>[^<]*</title>|<link rel="canonical"[^>]*>'
curl -s https://dipakniroula.com.np/sitemap.xml
```

- Search Console → URL Inspection → enter the URL → *Test live URL*: expect `Page fetch:
  Successful`, `Indexing allowed: Yes`, user-declared canonical present. Then **Request indexing**.
- Search Console → Sitemaps → submit `https://dipakniroula.com.np/sitemap.xml`.
- Known Google caveat: the static HTML contains the shell + metadata (the body content is
  rendered by WASM). Googlebot renders JavaScript, so content is indexable, but if rich results
  or instant no-JS content ever become important, the next step would be full pre-rendering
  (snapshot `#main` with a headless browser at build time) — not implemented yet.

## Domain / hosting facts

- GitHub Pages user site: `ecedreamer/ecedreamer.github.io` at `https://ecedreamer.github.io/`,
  which 301-redirects to the custom domain `https://dipakniroula.com.np/`.
- Custom domain: Cloudflare DNS (nameservers `miguel.ns.cloudflare.com`,
  `phoenix.ns.cloudflare.com`); apex A records `185.199.108–111.153`, `www` CNAME
  `ecedreamer.github.io`, all DNS-only (grey cloud). Root `CNAME` file + `public/CNAME` both
  contain `dipakniroula.com.np`. HTTPS is enforced in Pages settings.
- `public/og-image.png` is the default social card; `public/writings/<slug>/cover.png` is used as
  `og:image` for posts that start with that image.
