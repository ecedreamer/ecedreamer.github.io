---
name: Edit Experience Content
description: Use when adding or editing career content in content/experience/*.toml, content/education.toml or content/toolkit.toml, or when reviewing/polishing content on /experience and the home Experience highlight. Covers the TOML schema, validation rules, date formats, canonical tech names, writing review rules and verification.
---

# Edit Experience Content

All career data is file-based: TOML under `content/` is parsed and validated by `build.rs` at
compile time into typed Rust embedded in the WASM app (no runtime database or fetching).

```
content/
  experience/_template.toml     commented starter (files starting with _ are ignored)
  experience/<slug>.toml        one file per company; file name = URL anchor (/experience#<slug>)
  education.toml                [[education]] entries
  toolkit.toml                  [[categories]] for the home Toolkit + /experience "Toolkit across roles"
```

Full field reference and a complete example: `references/schema.md`.

## Workflow

1. Read the target file(s) plus `references/schema.md`. Preserve the user's facts and wording
   unless they asked for a review/polish.
2. Edit the TOML following the rules below. Keep section order: top-level keys → `[highlight]` →
   `[[positions]]` → `[[teams]]` → nested `[[teams.products]]` (products belong after the team's
   own keys and before the next `[[teams]]`).
3. If you add or change any `tech` item, make sure it exists under a category in
   `content/toolkit.toml` (otherwise the build prints a `cargo:warning` and lists it under "Other").
4. Build and check for warnings/errors:
   ```bash
   dx build --release --platform web 2>&1 | grep -E "error|warning|Client build completed"
   ```
   (A `dx and dioxus versions are incompatible` notice from dx 0.7.12 is harmless.)
5. Verify the rendered result with the `verify-site` skill (`/experience` + home
   `#experience`). Check: expected company/team/product counts, strips, durations, toolkit rows.
6. Ship via the `pr-workflow` skill.

## Rules that are easy to get wrong

- **Slug = file name.** Must be lowercase letters, digits and hyphens only (`guardsix.toml` →
  `/experience#guardsix`). No underscores, uppercase or spaces. `_template.toml` is ignored.
- **Sorting is automatic.** Companies sort by latest end date (`present` first), teams newest
  first by start, positions newest first. Don't reorder manually to force sequence.
- **Dates** (always quoted): `"YYYY-MM"` (`"2024-06"`), `"YYYY-M"` (`"2024-6"`),
  `"Mon YYYY"` / `"Month YYYY"` (`"Jun 2024"`, `"June 2024"`), or `"YYYY"`. `end` may also be
  `"present"` or `"now"`. Durations (`2 yrs 6 mos`) are computed only when the start has a month
  and the end has a month or is present; year-only dates display the year without a duration.
  `end` before `start` fails the build.
- **Tech is one merged list.** Use `tech = ["Rust", "Java", "Kafka", ...]` — never `stack` or
  `tools` (unknown fields fail validation). Put `tech` on a product, or once at team level when
  every product shares the same list. It renders as a single `TECH STACKS/TOOLS` row.
- **`[highlight]`** is optional and drives the home-page preview: `scope` (one sentence),
  `focus` (short product names), `tech` (list). The home feature uses the newest company (first
  after sorting); earlier companies become compact rows linking to `/experience#<slug>`.
- **Required vs optional** (see `references/schema.md`): company `name`, `short_name`, `kind`
  (`industry` | `teaching` | `founding`), `about`, `positions`, `teams`; every team needs
  `name`, `start`, `end`, `focus` and at least one product; every product needs `name`, `intro`
  and at least one non-empty contribution. `website`, `location`, `role`, `employment`, team
  `tech`, product `tech`, highlight fields are optional.
- **Validation is strict** (`deny_unknown_fields`): a typo like `contribution =` stops the build
  with file, line and expected fields. Read the error and fix the TOML, never work around it.
- **Stats** (`N products & systems`) and "Toolkit across roles" update automatically from the
  files; do not hardcode them.

## Reviewing / polishing writing

When the user asks to review, make it consistent, or improve writing, apply the `editorial-style`
skill. In short, for experience content:

- Fix typos, grammar and casual fragments (`or AMC in short`, `singals`, `&` → `and`).
- `about`: 1–2 neutral sentences on what the company does.
- `focus`: one sentence, present tense, ending with a period; what the team owns.
- `intro`: 1–2 sentences on what the product is and who it serves.
- `contributions`: 2–4 bullets, no trailing periods, each starting with a past-tense verb
  (Led, Designed, Developed, Built, Owned, Contributed, Integrated, Mentored, Instructed,
  Co-founded) followed by scope/outcome. Avoid vague "Involved as…".
- Canonical names: `Go` (not GO/Golang), `OpenTelemetry`, `OpAMP`, `React` (not ReactJS),
  `GitLab CI`, `Claude Code`, `scikit-learn`, `JavaScript`, `FastAPI`, `PostgreSQL`;
  `Guardsix (formerly Logpoint)`; US spelling `behavioral` (not behavioural).
- Role tags stay consistent: `Technical lead`, `Core contributor`, `Lead engineer`,
  `Architecture & development`, `Lecturer`, `Trainer & mentor`, `Co-founder`.
- Never invent numbers, dates, products or responsibilities. If a rewrite changes meaning
  (e.g. adding a tool, changing a role tag, interpreting `metrics` vs `things`), list those
  assumptions for the user to confirm in the final message.
