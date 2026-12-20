---
name: Site Design System
description: Use before adding or changing any page, section, component, CSS rule, icon, image or animation. Encodes the editorial design language (paper/ink/rust palette, Newsreader/Inter/JetBrains Mono typography, hairline rules, section anatomy, sticky header, dark closing block) and the anti-patterns to avoid so new UI stays hand-made and consistent, never "AI-generated fancy".
---

# Site Design System

All styles live in **`public/styles.css`** (hand-written CSS, custom properties, linked statically
from `index.html`). Components are Dioxus RSX in `src/components/`. No CSS framework, no UI or
animation library, no third-party requests (only self-hosted fonts and vendored Mermaid on posts
with diagrams).

## Visual direction

Editorial print feel: warm paper, near-black ink, **one** rust accent, serif display type,
hairline rules, numbered sections, generous whitespace, calm and legible at every size. It must
look like a thoughtful engineer's site — not a template or a landing page.

## Design tokens (`:root` in `public/styles.css` — use the variables, never raw hex)

| Token | Value | Use |
| --- | --- | --- |
| `--paper` | `#f4f1ea` | page background, text on ink |
| `--paper-deep` | `#eae4d7` | subtle fills (code chips) |
| `--ink` | `#1b1a17` | primary text, dark closing block, monogram |
| `--ink-soft` | `#35322c` | body prose on paper |
| `--muted` | `#6b665c` | metadata, captions, secondary text |
| `--rule` / `--rule-strong` | `#d8d2c4` / `#b3ac9b` | hairlines, list borders |
| `--accent` | `#a9431f` | rust accent: links on hover, role titles, indexes, bullets, italic hero last name |
| `--accent-soft` | `#dd8a63` | accent on dark surfaces |
| `--on-ink`, `--on-ink-muted`, `--on-ink-rule` | light text/rules on `.closing` | dark Contact + footer |
| fonts | `--font-serif`: Newsreader Variable · `--font-sans`: Inter Variable · `--font-mono`: JetBrains Mono Variable | see roles below |
| layout | container max `1120px`, gutter `clamp(20px, 5vw, 56px)`, section spacing `clamp(60px, 9vw, 108px)` | via `.container`, `.section` |

## Typography roles

- **Newsreader (serif):** hero `h1` (huge, italic rust last name), page titles (`.page-title`
  with rust dot), section titles, company/team/product-ish headings, `.prose p` (article body,
  About), `.contact-lead`, `.contact-email`, `.page-lead`.
- **Inter (sans):** navigation, buttons, project descriptions, contribution bullets, form/UI
  text, product names (`.product-name` 600 weight), footer links.
- **JetBrains Mono (mono):** eyebrows, indexes (`01`), periods/dates, kind labels, role tags,
  `TECH STACKS/TOOLS` strip labels, stack/tool lists, captions, footer meta — usually
  `text-transform: uppercase`, `letter-spacing: 0.1–0.16em`, small sizes `0.62–0.74rem`.
- Headings use sentence case in copy; labels are uppercased with CSS, not typed uppercase in data.
- Optical sizing: Newsreader headlines use tight letter-spacing (`-0.02em` to `-0.04em`) and
  line-height `0.92–1.15`.

## Layout & section patterns

- `.container` wraps content; `.section` adds top hairline + vertical rhythm.
- `.section-head`: mono accent index + serif title + flexible hairline (`.section-rule`).
- `.page-head`: eyebrow (rust dot + mono label), `.page-title` with accent dot, `.page-lead`.
- **Article-like blocks** (About prose, project list, writing list, company detail) are separated
  by hairlines and spacing — **not** cards, boxes or shadows.
- **Products** on `/experience` use a thin left border (`border-left: 1px solid var(--rule-strong)`)
  under their team; contributions use accent em-dash bullets.
- **Data rows** (toolkit, writing list, experience rows, post list): mono label/date column on the
  left + content on the right, hairline bottom borders. Collapse to stacked layout at 760px.
- **Closing block** (`.closing`, dark ink): Contact section, large serif email link, secondary
  mono meta, `SiteFooter` with dark-on-light footer links. Subpages reuse it for the footer only
  (`#main` is a flex column with `min-height: 100vh` so the footer sits at the bottom on short
  pages).
- **Header:** sticky masthead (`.site-header`, backdrop blur, `z-index: 60`), ink monogram `DN`
  + serif name + mono role; desktop `.nav-list` (text links with underline hover/aria-current
  accent); ≤760px a 44px hamburger `.menu-toggle` opens `.primary-nav` slide-down panel with large
  serif numbered links + "Get in touch" block, scrim (`.nav-scrim`) rendered outside `<header>`
  (backdrop-filter creates containing block for fixed children otherwise). The exported boot shell
  in `index.html` mirrors `.brand` markup/classes — keep them in sync.
- **Breakpoints:** `900px` (hero/about collapse), `760px` (mobile nav, stats 2×2, role rows,
  experience jump bar), `560px` (small touch tweaks), `1080px` (experience rail ↔ jump bar),
  `1100px` (Mermaid diagram breakout +230px).
- Sticky elements: `site-header` 71px desktop / 69px mobile; `[id] { scroll-margin-top: 88px }`;
  experience company anchors 100/124px; scrollspy offsets live in
  `src/components/pages/experience.rs`. Section links from other pages use `SectionLink` +
  pending-section state in `src/paths.rs` with instant scrolling.

## Motion

Only two kinds: the hero entrance (`rise` fade/translate once) and small `0.18–0.25s` colour/
border/arrow/transform hovers plus panel/scrim fade. Everything must be disabled under
`prefers-reduced-motion: reduce` (already handled globally with `!important`). No scroll-jacking,
parallax, typing effects, counters, confetti or reveal-on-scroll libraries.

## Anti-patterns — do not introduce

- Gradients (text or background), glassmorphism, glows, neon/dark mode, floating blobs, noisy
  textures, drop shadows on content blocks, big rounded "cards" or pill walls.
- Icon libraries (Font Awesome, Lucide, etc.), emoji in UI copy, decorative badges, progress bars
  or percentage circles.
- Generic marketing/AI copy ("Passionate developer crafting digital experiences", "Let's build
  something amazing", "My Journey"). Use the real, plain wording in `editorial-style`.
- New fonts, CSS frameworks, animation libraries, CDN scripts or trackers. Mermaid is the only
  vendored library and loads only on posts with diagrams.
- Injecting CSS from JS/WASM (`document::Link`) — stylesheet is linked statically in `index.html`
  to prevent FOUC. New global CSS goes in `public/styles.css`; keep CSS hand-written and grouped
  with section comments.

## Accessibility & quality bar

- Semantic landmarks (`header`, `nav`, `main#content`, `footer`), one `<h1>` per page, skip link,
  visible `:focus-visible` outline, `aria-current` on the active nav item.
- Buttons need `type` + `aria-label`/`aria-expanded`/`aria-controls`; icon-only controls need an
  accessible name; decorative glyphs get `aria-hidden="true"`; diagrams get captions (used as SVG
  `aria-label`); explicit `alt` on images; form controls labelled.
- Colour contrast on paper and ink surfaces must stay AA+ (muted `#6b665c` on paper ~5:1, accent
  `#a9431f` on paper ~5.3:1, `--accent-soft` on ink > 6:1).
- Touch targets ≥ 44px on mobile controls; no horizontal page overflow at 320–1440px.
- Keep Lighthouse at 100 / 100 / 100 (Accessibility, Best Practices, SEO).

## Before shipping UI changes

1. Reuse existing classes/tokens; add new CSS only in the relevant section of `public/styles.css`
   with a short comment header if it is a new area.
2. Check desktop (1440) and mobile (390, optionally 320/820) screenshots.
3. Run the `verify-site` skill and confirm Lighthouse scores before opening a PR.
