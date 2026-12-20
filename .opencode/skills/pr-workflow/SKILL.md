---
name: PR Workflow
description: Use whenever making any change in this repo (code, content, styles, docs). Covers syncing main, creating a topic branch, verifying, pushing, opening a pre-filled GitHub pull request page, and checking the deploy after the user merges. Never commit or push directly to main.
---

# PR Workflow

Project: `/Users/dni_mac/MyWorks/dipak_static_site`
GitHub repo: `ecedreamer/ecedreamer.github.io` (live at `https://dipakniroula.com.np/`)
Auth: SSH key `~/.ssh/decedreamer_githuhub` only. There is **no `gh` CLI and no API token** on this
machine, so the agent cannot create/edit/merge PRs through the API. The agent pushes a branch and
opens a **pre-filled compare page** in the user's browser; the user clicks *Create pull request*
and merges.

## Hard rules

- Never commit or push directly to `main`; never force-push; never merge a PR yourself.
- One branch per task, branched from up-to-date `main`. If the user says "in the same PR", push
  another commit to the same branch.
- GitHub Pages deploys only from pushes to `main` (the `Deploy to GitHub Pages` workflow).
- Do not rewrite or discard the user's work. GitHub UI commits (e.g. `CNAME`) or user edits may
  appear on `origin/main` at any time — always fetch first.

## 1. Start from latest main

```bash
export GIT_SSH_COMMAND="ssh -i ~/.ssh/decedreamer_githuhub -o IdentitiesOnly=yes -o BatchMode=yes"
git fetch origin
git checkout main
git merge --ff-only origin/main
git checkout -b <type>/<short-topic>
```

Branch names: `content/<topic>` (articles, experience TOML), `feat/<topic>`, `fix/<topic>`,
`chore/<topic>`.

## 2. Make changes and verify

- Run `dx build --release --platform web` at minimum; use the `verify-site` skill for anything
  affecting the rendered site, routes, content, CSS or JavaScript.
- **Sync docs, skills and related files (every change):** load the `maintain-skills` skill and
  apply its sync map. If the change touches schema, routes, deploy/PR workflow, Mermaid, design
  tokens, verification scripts, CI or README, update those files in the same branch. Then run
  `python3 scripts/check_skills.py` — it must print `OK`. (CI `Validate PR` also runs
  `check_skills.py`, the build, `generate_routes.py` and HTTP status checks on the pull request;
  the deploy workflow runs `check_skills.py` before building.)
- Never commit `target/`, temp scripts, screenshots or test artefacts.
- Commit message: imperative one-line summary, blank line, short bullet body.
- Stage explicitly (`git add -A` is fine in this repo after checking `git status`).

## 3. Push the branch

```bash
git push -u origin <branch>     # first push
git push origin <branch>        # later updates (e.g. "in the same PR")
```

## 4. Open (or update) the PR

If the user already created a PR for this branch, pushing updates it automatically — say so.
Otherwise generate a pre-filled compare URL and open it in the browser:

```bash
URL=$(python3 - <<'PY'
import urllib.parse
title = "Short PR title"
body = """## Summary
- What changed and why

## Testing
- What was verified (commands + results)

## Docs, skills & related files
- Updated `.opencode/skills/...` (which) and/or README/templates/scripts, or "not affected — content-only change"
- `python3 scripts/check_skills.py` passes
"""
base = "https://github.com/ecedreamer/ecedreamer.github.io/compare/main...<branch>"
print(base + "?expand=1&title=" + urllib.parse.quote(title) + "&body=" + urllib.parse.quote(body))
PY
)
open "$URL"
```

PR bodies follow `.github/pull_request_template.md`: always include the **Docs, skills & related
files** section from the `maintain-skills` skill (which skills/docs changed, or why nothing
changed).

In the final message include the PR link, the branch + commit hash, what was verified, and tell the
user to click **Create pull request → merge**. Merging to `main` triggers the deploy.

## 5. After the user merges — verify the deploy

1. Workflow `Deploy to GitHub Pages` runs on the merge commit (~1–2 min): Rust + `dx build`,
   stylesheet cache-bust (`styles.css?v=<short-sha>`), `scripts/generate_routes.py`, Pages deploy.
2. Poll the live site until the stylesheet hash matches the merge commit:

   ```bash
   SHORT=<first-7-chars-of-merge-commit>
   for i in $(seq 1 40); do
     v=$(curl -s -m 10 https://dipakniroula.com.np/ | grep -o -E 'styles.css\?v=[a-f0-9]+' | head -1)
     [ "$v" = "styles.css?v=$SHORT" ] && { echo deployed; break; }
     sleep 8
   done
   ```

3. Check the affected live URLs (status + content): `/`, `/experience`, `/writings`,
   `/writings/<slug>` should be **200**; unknown paths 404 with the custom 404 page.
   `https://ecedreamer.github.io/` redirects (301) to `https://dipakniroula.com.np/`.
4. Sync local `main` (`git fetch origin && git checkout main && git merge --ff-only origin/main`)
   before starting the next task.

## Local preview

Start a local static server only when needed (see `verify-site` skill) and stop background servers
you started when finished, unless the user is actively previewing.
