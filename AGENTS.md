# AGENTS.md — working in this repository

Static personal portfolio for **Dipak Niroula** — Dioxus 0.7 (Rust → WebAssembly), hand-written
CSS, content in Markdown + TOML, deployed to GitHub Pages at <https://dipakniroula.com.np/>
(repo `ecedreamer/ecedreamer.github.io`). Project root: `/Users/dni_mac/MyWorks/dipak_static_site`.

## Skills (`.opencode/skills/`) — read the matching one before acting

| Skill | Load when |
| --- | --- |
| `pr-workflow` | **Every change.** Branch from latest `main`, verify, push, open a pre-filled PR page; verify deploy after the user merges. |
| `maintain-skills` | **Every change.** Sync map for docs, skills, templates, scripts, smoke tests, CI and README so nothing is left stale. |
| `verify-site` | Before/after any change to routes, content, components, CSS or scripts. Build, static routes, local server, Playwright smoke test, Lighthouse bar. |
| `edit-experience` | Editing `content/experience/*.toml`, `content/education.toml`, `content/toolkit.toml`, or reviewing `/experience` content. |
| `publish-writing` | Creating/editing posts in `writings/`, cover art, images, Mermaid diagrams. |
| `site-design-system` | Any page, section, component, CSS, icon, image or animation change. |
| `editorial-style` | Writing, reviewing or polishing any prose (articles, TOML copy, page text, meta descriptions). |

Skills are advertised automatically by description; the user can also invoke one with `@<skill-id>`.

## Non-negotiables

- **Never commit or push directly to `main`**, never force-push, never merge PRs. Branch → push →
  open pre-filled compare URL (`open "$URL"`) → user clicks *Create pull request* and merges.
  There is no `gh` CLI or API token here; SSH key is `~/.ssh/decedreamer_githuhub`.
- **Nothing changes alone:** any system change (schema, routes, build/deploy, Mermaid, design
  tokens, scripts, workflow) must update its docs/skills/related files in the same branch
  (`maintain-skills` map). Run `python3 scripts/check_skills.py` before committing.
- **Verify before PR:** `dx build --release --platform web`, then
  `python3 scripts/generate_routes.py "$OUT"`; run `verify-site` (smoke test) for rendered-site
  changes. Lighthouse bar is 100 / 100 / 100 on real pages.
- **Never invent facts, metrics, dates, tools or responsibilities** in content. Polish typos and
  grammar without changing meaning; list meaning-changing assumptions for the user to confirm.
- **Design stays editorial** (paper/ink/rust, Newsreader/Inter/JetBrains Mono, hairline rules):
  no gradients, glass cards, icon libraries, emojis, marketing/AI copy, new fonts or third-party
  scripts (only self-hosted Mermaid on posts with diagrams).
- **Never commit** `target/`, temp scripts, screenshots, secrets or `.DS_Store`.
- Stop local servers you started when finished, unless the user is actively previewing.

## Quick reference

```bash
# Sync main & branch (in a fresh session, first set GIT_SSH_COMMAND)
export GIT_SSH_COMMAND="ssh -i ~/.ssh/decedreamer_githuhub -o IdentitiesOnly=yes -o BatchMode=yes"
git fetch origin && git checkout main && git merge --ff-only origin/main
git checkout -b <type>/<topic>

# Build + static routes + checks
python3 scripts/check_skills.py
dx build --release --platform web
OUT=target/dx/dipak-niroula-portfolio/release/web/public
python3 scripts/generate_routes.py "$OUT"
python3 .opencode/skills/verify-site/scripts/static_server.py "$OUT" 8080 &
# smoke test instructions + Playwright setup: see verify-site skill
```

- Live URLs: `/`, `/experience`, `/writings`, `/writings/<slug>` (static HTML, HTTP 200);
  unknown paths → `404.html` (404, `noindex`).
- CI: `Validate PR` (check_skills + build + route/status checks) on pull requests;
  `Deploy to GitHub Pages` on push to `main`.
- Content entry points: `content/experience/*.toml`, `content/education.toml`,
  `content/toolkit.toml`, `writings/*.md`, `src/data/projects.rs`, `src/data/profile.rs`.
- Detailed conventions live in `.opencode/skills/` and `README.md`; keep all of them in sync.
