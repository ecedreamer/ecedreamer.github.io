#!/usr/bin/env python3
"""Check that docs, agent skills, scripts, routes and CI stay in sync with the code.

Usage:
    python3 scripts/check_skills.py [--root <repo-root>]

Runs locally (see the `maintain-skills` and `pr-workflow` skills) and in CI
(`Validate PR` and `Deploy to GitHub Pages` workflows). Exits 0 when everything
is in sync, 1 with actionable messages otherwise.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
if "--root" in sys.argv:
    ROOT = Path(sys.argv[sys.argv.index("--root") + 1]).resolve()

errors: list[str] = []
checks = 0


def fail(message: str) -> None:
    errors.append(message)


def rel(path: Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)


def read(path: Path, *, required: bool = True) -> str:
    if not path.is_file():
        if required:
            fail(f"missing required file: {rel(path)}")
        return ""
    return path.read_text(encoding="utf-8")


# ---------------------------------------------------------------------------
# 1. Skills: structure, front matter, and every skill listed in AGENTS.md + README
# ---------------------------------------------------------------------------

skills_dir = ROOT / ".opencode/skills"
skill_dirs = (
    sorted(p for p in skills_dir.iterdir() if p.is_dir() and (p / "SKILL.md").is_file())
    if skills_dir.is_dir()
    else []
)
if not skill_dirs:
    fail(".opencode/skills/: no skills found")
skill_ids = [p.name for p in skill_dirs]

for directory in skill_dirs:
    checks += 1
    text = read(directory / "SKILL.md")
    if not text.startswith("---\n") or "\n---\n" not in text[4:]:
        fail(f"{rel(directory / 'SKILL.md')}: missing YAML front matter (--- ... ---)")
        continue
    front = text[4 : text.index("\n---\n", 4)]
    for key in ("name:", "description:"):
        if not re.search(rf"^{key}\s*\S", front, flags=re.M):
            fail(f"{rel(directory / 'SKILL.md')}: front matter is missing `{key}`")

agents_path = ROOT / "AGENTS.md"
agents_text = read(agents_path)
for skill_id in skill_ids:
    checks += 1
    if f"`{skill_id}`" not in agents_text:
        fail(
            f"AGENTS.md does not list skill `{skill_id}` — add it to the skill table "
            "(see maintain-skills sync map)"
        )

readme_text = read(ROOT / "README.md")
for skill_id in skill_ids:
    checks += 1
    if skill_id not in readme_text:
        fail(
            f"README.md does not mention skill `{skill_id}` — update the agent skills list "
            "(see maintain-skills sync map)"
        )

# ---------------------------------------------------------------------------
# 2. Repo-relative paths mentioned in skills / AGENTS.md must exist
# ---------------------------------------------------------------------------

PATH_ROOTS = (
    ".opencode/",
    "content/",
    "scripts/",
    "src/",
    "public/",
    "writings/",
    ".github/",
    "assets/",
)
INLINE_CODE = re.compile(r"`([^`\n]+)`")
SKIP_PREFIXES = ("target/", "dist/", "node_modules/")


def check_referenced_paths(md_file: Path, text: str) -> None:
    global checks
    skill_dir: Path | None = None
    try:
        parts = md_file.relative_to(skills_dir).parts
        if len(parts) > 1:
            skill_dir = skills_dir / parts[0]
    except ValueError:
        pass

    for raw in INLINE_CODE.findall(text):
        token = raw.strip()
        if not token or " " in token:
            continue
        if token.startswith(("http://", "https://", "/", "~", "$")):
            continue
        if any(ch in token for ch in "<>*{}?$|") or "..." in token or "…" in token:
            continue  # placeholders, globs, template strings
        if token.startswith(SKIP_PREFIXES):
            continue
        base = token.rstrip("/")
        candidates: list[Path] = []
        if token.startswith(PATH_ROOTS):
            candidates.append(ROOT / base)
        if skill_dir is not None and token.split("/")[0] in ("scripts", "references", "templates"):
            candidates.append(skill_dir / base)
        if not candidates:
            continue
        checks += 1
        if not any(candidate.exists() for candidate in candidates):
            where = " or ".join(rel(candidate) for candidate in candidates)
            fail(f"{rel(md_file)}: referenced path `{token}` no longer exists ({where})")


markdown_files = sorted(skills_dir.rglob("*.md")) if skills_dir.is_dir() else []
for md in markdown_files:
    check_referenced_paths(md, md.read_text(encoding="utf-8"))
if agents_text:
    check_referenced_paths(agents_path, agents_text)

# ---------------------------------------------------------------------------
# 3. build.rs TOML fields must be documented in edit-experience schema
# ---------------------------------------------------------------------------

build_text = read(ROOT / "build.rs")
schema_text = read(skills_dir / "edit-experience/references/schema.md")
edit_experience_text = read(skills_dir / "edit-experience/SKILL.md")
RAW_TOML_STRUCTS = [
    "CompanyFile",
    "HighlightFile",
    "PositionFile",
    "TeamFile",
    "ProductFile",
    "EducationEntry",
    "CategoryFile",
]
for struct_name in RAW_TOML_STRUCTS:
    match = re.search(rf"struct\s+{struct_name}\s*\{{(.*?)\n\}}", build_text, flags=re.S)
    if not match:
        fail(
            f"build.rs: struct `{struct_name}` not found — update edit-experience/references/schema.md "
            "and scripts/check_skills.py (RAW_TOML_STRUCTS)"
        )
        continue
    fields = re.findall(r"^\s*(?:pub\s+)?([a-zA-Z_][a-zA-Z0-9_]*)\s*:", match.group(1), flags=re.M)
    for field in fields:
        checks += 1
        if not re.search(rf"\b{re.escape(field)}\b", schema_text):
            fail(
                f"build.rs {struct_name}.{field} is not documented in "
                ".opencode/skills/edit-experience/references/schema.md — document the new/renamed "
                "TOML field (see maintain-skills)"
            )

# ---------------------------------------------------------------------------
# 4. Toolkit categories must be documented
# ---------------------------------------------------------------------------

toolkit_text = read(ROOT / "content/toolkit.toml")
for name in re.findall(r'\[\[categories\]\][^\[]*?name\s*=\s*"([^"]+)"', toolkit_text, flags=re.S):
    checks += 1
    if name not in edit_experience_text and name not in schema_text:
        fail(
            f"content/toolkit.toml category `{name}` is not mentioned in edit-experience skill/schema — "
            "add it to the category list (see maintain-skills)"
        )

# ---------------------------------------------------------------------------
# 5. Static routes: src/main.rs ⇄ generate_routes.py ⇄ smoke.cjs
# ---------------------------------------------------------------------------

main_text = read(ROOT / "src/main.rs")
route_texts = re.findall(r'#\[route\("([^"]+)"\)\]', main_text)
static_routes = sorted(
    route
    for route in route_texts
    if route != "/" and not any(seg.startswith(":") for seg in route.strip("/").split("/"))
)

generate_text = read(ROOT / "scripts/generate_routes.py")
smoke_text = read(skills_dir / "verify-site/scripts/smoke.cjs")

for route in static_routes:
    checks += 2
    if f'"{route}"' not in generate_text and f"'{route}'" not in generate_text:
        fail(
            f"route `{route}` exists in src/main.rs but scripts/generate_routes.py does not write a "
            "static page for it — add it to the generator, sitemap and verify-site/references/routes-seo.md"
        )
    if f"'{route}'" not in smoke_text and f'"{route}"' not in smoke_text:
        fail(
            f"route `{route}` exists in src/main.rs but is not covered by "
            ".opencode/skills/verify-site/scripts/smoke.cjs — add it to the routes list"
        )

generated_static = sorted(set(re.findall(r'write\("(/[^"]+)"', generate_text)))
for route in generated_static:
    checks += 1
    if route not in static_routes:
        fail(
            f"scripts/generate_routes.py writes a page for `{route}` but that route is not in "
            "src/main.rs — remove the generator block or restore the route"
        )

# ---------------------------------------------------------------------------
# 6. Workflows, scripts and templates that the skills rely on
# ---------------------------------------------------------------------------

REQUIRED_FILES = [
    "scripts/generate_routes.py",
    "scripts/check_skills.py",
    ".github/workflows/deploy.yml",
    ".github/workflows/validate.yml",
    ".github/pull_request_template.md",
    ".opencode/skills/verify-site/scripts/static_server.py",
    ".opencode/skills/verify-site/scripts/smoke.cjs",
    ".opencode/skills/publish-writing/scripts/cover.template.mjs",
    "public/vendor/mermaid.min.js",
    "public/styles.css",
    "index.html",
]
for required in REQUIRED_FILES:
    checks += 1
    if not (ROOT / required).is_file():
        fail(f"missing `{required}` — referenced by the skills/CI (see maintain-skills)")

deploy_text = read(ROOT / ".github/workflows/deploy.yml")
for needle, hint in [
    ("dx build --release --platform web", "web build step"),
    ("scripts/generate_routes.py", "static route generation step"),
    ("styles.css?v=", "stylesheet cache-bust step"),
    ("scripts/check_skills.py", "docs/skills sync check step"),
    ("actions/upload-pages-artifact", "Pages artifact upload"),
    ("actions/deploy-pages", "Pages deploy"),
]:
    checks += 1
    if needle not in deploy_text:
        fail(f".github/workflows/deploy.yml is missing `{needle}` ({hint}) — update the workflow and skills (see maintain-skills)")

validate_text = read(ROOT / ".github/workflows/validate.yml")
for needle in ("pull_request", "scripts/check_skills.py", "dx build --release --platform web", "scripts/generate_routes.py"):
    checks += 1
    if needle not in validate_text:
        fail(f".github/workflows/validate.yml is missing `{needle}` — PR validation must run sync, build and route checks")

pr_template = read(ROOT / ".github/pull_request_template.md")
for needle in ("maintain-skills", "scripts/check_skills.py"):
    checks += 1
    if needle not in pr_template:
        fail(f".github/pull_request_template.md must mention `{needle}` so manual PRs remember docs/skills sync")

pr_skill_text = read(skills_dir / "pr-workflow/SKILL.md")
for needle in ("check_skills.py", "maintain-skills", "pull_request_template.md"):
    checks += 1
    if needle not in pr_skill_text:
        fail(f".opencode/skills/pr-workflow/SKILL.md must reference `{needle}` — keep the PR workflow in sync")

# ---------------------------------------------------------------------------
# Report
# ---------------------------------------------------------------------------

if errors:
    print(f"FAIL: {len(errors)} docs/skills sync issue(s) found ({checks} checks run)\n")
    for index, message in enumerate(errors, start=1):
        print(f"  {index}. {message}")
    print("\nFix the files above in this branch (see .opencode/skills/maintain-skills/SKILL.md), then re-run:")
    print("  python3 scripts/check_skills.py")
    sys.exit(1)

print(f"OK: {checks} docs/skills/scripts sync checks passed.")
