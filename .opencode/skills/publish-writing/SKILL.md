---
name: Publish Writing
description: Use when creating or editing an article in writings/ (Markdown posts), adding cover art or diagrams with Mermaid, or checking how a post renders on /writings and its detail page. Covers front matter, images, Mermaid 13 conventions, captions, verification and the PR hand-off.
---

# Publish Writing

Posts are Markdown files in `writings/`. `build.rs` parses front matter, renders Markdown with
`pulldown-cmark` (tables, task lists, footnotes, strikethrough, smart punctuation) and embeds the
HTML + metadata into the app. The static route `/writings/<slug>` is generated from the build
output by `scripts/generate_routes.py` (HTTP 200, canonical, OG/Twitter, BlogPosting + Breadcrumb
JSON-LD, cover image as `og:image`).

## 1. Create the post

- File: `writings/<slug>.md` — the file name becomes the URL slug. Use lowercase letters, digits
  and hyphens only (`writings/modern-software-design-development-with-ai-2026-2027.md`).
- Ignored files: `README.md` and names starting with `_` (e.g. `_draft.md`). A post with
  `draft: true` in front matter is skipped by the build.
- Front matter:

  ```md
  ---
  title: "Post title as displayed (H1 is rendered from this — don't add an H1 in the body)"
  date: 2026-12-19              # YYYY-MM-DD, required; posts sorted newest first
  summary: "One or two sentences shown in lists, at the top of the post and as meta description."
  ---
  ```

  Optional: `slug = "custom-slug"`, `draft = true`.
- Start the body with the cover image (optional but standard here):
  `![Cover illustration: <title>](/writings/<slug>/cover.png)`
- Structure: `##` sections, `###` sub-sections, short paragraphs, bullet lists, blockquotes,
  tables, fenced code blocks (languages give syntax styling), task lists `- [ ]`, and inline
  formatting. Reading time (`N min read`) is computed (words / 200).

## 2. Images and cover art

- Put post images in `public/writings/<slug>/` (e.g. `cover.png`). Reference them with a leading
  slash: `![alt](/writings/<slug>/cover.png)`. The **first** Markdown image in the body is used as
  the post's `og:image`; without one it falls back to `/og-image.png`.
- Cover illustration: 1200×630 PNG in the site's editorial style (paper `#f4f1ea`, ink `#1b1a17`,
  rust `#a9431f`, Newsreader/Inter/JetBrains Mono fonts, "DN" monogram lockup, kicker "Essay ·
  Month Year"). Use `scripts/cover.template.mjs`:
  1. Copy it into a directory where `playwright-core` is installed (see `verify-site` skill) —
     it embeds fonts from `public/fonts/` directly, so no server is needed.
  2. Edit the `CONFIG` block (output path, kicker, title HTML, footer line).
  3. Run `node cover.mjs`, then check the PNG visually (read the file) and keep it under
     `public/writings/<slug>/cover.png`.

## 3. Mermaid diagrams

Fenced ` ```mermaid ` blocks are rendered client-side into SVG by `MermaidLoader`
(`src/components/mermaid_loader.rs`) with self-hosted Mermaid 13 (`public/vendor/mermaid.min.js`,
only fetched when a post has diagrams). **Read `references/mermaid.md` before writing diagrams**
— it has the palette `classDef`s, layout rules and Mermaid 13 quirks that keep diagrams readable
and on-brand.

Quick rules:
- Prefer `flowchart TB` for chains of 3+ steps; `sequenceDiagram` with at most 4 `participant`s
  and short messages. Quote node labels; break lines explicitly with `<br/>` and keep each line
  short (≤ ~18 characters) to avoid awkward mid-word wraps.
- Use the standard palette classes (`soft`, `accent`, `ink`, `warn`, `safe`) from
  `references/mermaid.md`; no custom colours outside the paper/ink/rust palette.
- Caption every diagram with a raw HTML paragraph right after the block (blank lines around it):

  ```html
  <p class="figure-caption">Figure 1 — Short caption describing the diagram.</p>
  ```

  Captions are styled mono captions and automatically become the SVG's `aria-label`.
- Don't add `%%{init}%%` theme directives; theming and sizing are handled globally.

## 4. Review and verify

1. Review the prose with the `editorial-style` skill if the user asked for polishing/rewriting;
   never change technical meaning or facts silently.
2. Build and generate routes (or use the `verify-site` skill):
   ```bash
   dx build --release --platform web
   OUT=target/dx/dipak-niroula-portfolio/release/web/public
   python3 scripts/generate_routes.py "$OUT"
   ```
3. On the article page verify: cover image loads (1200×630), every diagram renders
   (`div.mermaid.is-rendered svg` count = number of mermaid blocks, zero `.is-error`), captions
   present, tables/checkboxes render, no console errors, no horizontal page overflow at 390 px
   (wide diagrams scroll inside their frame), HTTP 200 on `/writings/<slug>`, and Lighthouse
   100 Accessibility / 100 Best Practices / 100 SEO.
4. Check `/writings` lists the new post at the top and the home **Writing** section previews the
   latest three posts. `sitemap.xml` picks up the post automatically at deploy time.
5. Open the PR with the `pr-workflow` skill. If the user asks to remove a post, delete the `.md`
   (and optionally its `public/writings/<slug>/` images) and push to the same branch.
