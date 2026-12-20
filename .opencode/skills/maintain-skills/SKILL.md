---
name: Maintain Docs and Skills
description: Use whenever a change adds, removes or modifies system behavior covered by project documentation — build.rs/TOML schema, routes and generate_routes.py, deploy or PR workflow, Mermaid loader/vendor, design tokens or shared CSS, verification scripts, or any feature whose conventions live in .opencode/skills/, README.md or AGENTS.md. Keeps docs, skills, templates, scripts, smoke tests and CI in sync in the same branch/PR.
---

# Maintain Docs, Skills and Related Files

**Rule: nothing changes alone.** Any change to how this repository works must land with the
matching updates to `.opencode/skills/`, `AGENTS.md`, `README.md`, templates, scripts, smoke tests
and CI — in the same branch and PR. `scripts/check_skills.py` (run locally and by CI) catches the
most common drift, but it cannot judge everything, so apply the map below yourself.

## 1. Inspect what changed

```bash
git fetch origin && git diff --stat origin/main...HEAD     # or: git status / git diff
```

For every changed file, ask: *does an instruction in `.opencode/skills/`, `AGENTS.md`,
`README.md`, a template, a script or CI describe this behaviour?* If yes, update it now.

## 2. Sync map — change ⇒ files to update

| If the change touches… | Update in the same PR |
| --- | --- |
| `build.rs` raw TOML structs/fields/validation, `content/experience/_template.toml`, date parsing, error messages, sorting/duration rules | `.opencode/skills/edit-experience/SKILL.md`, `edit-experience/references/schema.md` |
| `content/toolkit.toml` categories or item conventions, home Toolkit / "Toolkit across roles" logic | `edit-experience/SKILL.md`, `edit-experience/references/schema.md` |
| Experience/home-highlight behaviour, experience components, stats strip, editorial rules for content | `edit-experience/SKILL.md`, `editorial-style/SKILL.md`, `site-design-system/SKILL.md` (if layout changed) |
| Front matter fields in `build.rs` (`parse_front_matter`), Markdown rendering options, reading time, `writings/` conventions | `.opencode/skills/publish-writing/SKILL.md`, `publish-writing/references/mermaid.md` (if diagrams affected) |
| `src/components/mermaid_loader.rs`, `public/vendor/mermaid.min.js`, Mermaid `--mermaid-*` variables/diagram CSS, caption → aria-label logic | `publish-writing/references/mermaid.md`, `publish-writing/SKILL.md` |
| Cover/image conventions, OG image defaults, `public/og-image.png`, `public/writings/` layout | `publish-writing/SKILL.md`, `publish-writing/scripts/cover.template.mjs`, `verify-site/references/routes-seo.md` |
| `Route` enum in `src/main.rs`, pages under `src/components/pages/`, redirects/404 behaviour, `scripts/generate_routes.py`, title/description/canonical/JSON-LD/sitemap/robots generation | `verify-site/references/routes-seo.md`, `verify-site/SKILL.md`, `verify-site/scripts/smoke.cjs` (add the new route), `README.md` route table |
| `.github/workflows/deploy.yml` (build steps, cache-bust, generator, Pages actions) or `.github/workflows/validate.yml` | `verify-site/SKILL.md`, `verify-site/references/routes-seo.md`, `pr-workflow/SKILL.md`, `README.md` deployment section |
| Design tokens, typography roles, breakpoints, header/mobile nav, section patterns, closing block, motion rules, accessibility bar in `public/styles.css` or shared components | `site-design-system/SKILL.md` |
| New/changed verification scripts, servers, smoke checks, Lighthouse bar | `verify-site/SKILL.md`, `verify-site/scripts/`, `verify-site/references/routes-seo.md` |
| Branch/PR/deploy process, remote/auth, pre-filled PR workflow, PR template | `pr-workflow/SKILL.md`, `.github/pull_request_template.md`, `AGENTS.md` |
| Voice, spelling, casing, structured-content rules, canonical names | `editorial-style/SKILL.md`, `edit-experience/SKILL.md` (content conventions) |
| A new skill, removed skill, renamed skill ID or moved files | `AGENTS.md` skill table, `README.md` skills list, `scripts/check_skills.py` (if it checks skill-specific facts), cross-references in other skills |
| Any user-visible feature/workflow/command documented in `README.md` | `README.md` (sections, project structure, commands, routes) and `AGENTS.md` if it affects how agents work |

Removing a feature? Remove or rewrite the stale instructions too — do not leave skills describing
things that no longer exist.

## 3. Keep the checks true

- If you add a new static route: add it to `scripts/generate_routes.py`, to
  `verify-site/scripts/smoke.cjs`, and to `verify-site/references/routes-seo.md`.
- If you add a TOML field/rule: document it in `edit-experience/references/schema.md` (the checker
  compares `build.rs` fields against this file).
- If you add a skill: list it in `AGENTS.md` and `README.md` (the checker requires every skill ID
  to appear there).
- If you add an invariant the checker can verify, extend `scripts/check_skills.py` and mention the
  check in this skill.

## 4. Verify before committing

```bash
python3 scripts/check_skills.py
dx build --release --platform web
OUT=target/dx/dipak-niroula-portfolio/release/web/public
python3 scripts/generate_routes.py "$OUT"
```

- `check_skills.py` must print `OK` (exit 0). Fix every reported drift; do not silence checks.
- For rendered-site changes also run the `verify-site` skill (smoke test + Lighthouse when
  relevant).
- CI `Validate PR` runs `check_skills.py`, the web build, route generation and HTTP status
  checks on every pull request; `Deploy to GitHub Pages` also runs `check_skills.py` before
  building, so stale docs cannot reach `main`.

## 5. Record it in the PR

Every PR body must include a **Docs, skills & related files** section (see
`.github/pull_request_template.md`), e.g.:

```md
## Docs, skills & related files
- Updated `.opencode/skills/edit-experience/references/schema.md` (new `links` field)
- Updated `README.md` schema example
- `python3 scripts/check_skills.py` passes
```

or `Not affected — content-only change` when nothing documented changed. Load `pr-workflow`
for branching, pushing, the pre-filled compare URL and post-merge verification.
