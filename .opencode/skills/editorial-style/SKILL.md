---
name: Editorial Style
description: Use when writing, reviewing or polishing any prose in this repo — articles in writings/, experience and education TOML, project descriptions, page copy, meta descriptions or summaries. Covers voice, spelling, casing, structure rules and the review protocol so edits stay consistent and never invent facts.
---

# Editorial Style

The site's voice is the author's own: a senior backend engineer explaining things plainly to peers.
Editorial, understated, specific. Never marketing copy.

## Voice

- First person when talking about his work (`I build…`, `I led…`), plain third person for
  descriptions (`Dipak Niroula is…`).
- Short to medium sentences, active voice, concrete nouns and verbs. Explain *why* something
  matters; prefer trade-offs over absolutes.
- Calm confidence: no hype, no exclamation marks, no rhetorical questions in headings.
- Avoid AI/LLM-sounding filler: *passionate, crafting digital experiences, leverage, seamless,
  cutting-edge, robust solutions, in today's fast-paced world, delve, game-changer, unlock,
  elevate, journey (as metaphor), testament to, navigate the landscape*. Use the specific thing
  instead ("builds data pipelines" not "crafts innovative solutions").

## Mechanics

- **Spelling:** US English (`behavior`, `behavioral`, `analyze`, `organization`, `optimize`,
  `color`). Keep proper names/product spellings untouched.
- **Dashes:** em dash with spaces for asides (` — `); en dash in date/score ranges
  (`2022 – 2024`, `2026–2027` in prose ranges). Don't overuse dashes; commas or parentheses are fine.
- **Apostrophes/quotes:** TOML/component text may use curly `’` (consistent with the site);
  Markdown prose may use straight or curly but be consistent within a file.
- **Headings:** sentence case (`Selected work`, `Toolkit across roles`, `How we got here`).
  Article titles and proper product names keep their own casing (`Core SIEM Engine`,
  `Guardsix (formerly Logpoint)`).
- **Labels/metadata:** store in normal prose case (`Tech Stacks/Tools`, `Full-time`,
  `Technical lead`); CSS uppercases mono labels. Don't type `TECH STACKS/TOOLS` in data.
- **Numbers/units:** `1,000+`, `13+ years`, `4 yrs 11 mos` (auto-generated durations), `3–4`.
- **Links:** descriptive link text; no "click here".

## Structured content conventions

| Field | Convention |
| --- | --- |
| `about` (company) | 1–2 neutral sentences: what the company does, for whom. |
| `focus` (team) | One sentence, present tense, ends with a period: what the team owns. |
| `intro` (product) | 1–2 sentences: what it is, who uses it, why it exists. No bullets. |
| `contributions` | 2–4 bullets, no trailing periods, parallel mood, start with a past-tense verb (Led, Designed, Developed, Built, Owned, Contributed, Integrated, Automated, Mentored, Instructed, Co-founded). Each ≤ ~30 words: action + scope/outcome. Avoid "Involved as…", "Active development…", "Responsible for…". |
| `scope` (highlight) | One sentence summarising the current role's domain; may end with tech list. |
| `focus` (highlight) | Short product names, 2–5 items (`Core SIEM Engine`, `Anomaly Detection Engine`). |
| `summary` (post) | 1–2 sentences; the hook for the list and meta description. |
| Meta descriptions | ~140–160 characters, plain, includes name/role or article topic. |

Canonical technology names: `Go`, `Rust`, `Java`, `Python`, `JavaScript`, `TypeScript`, `React`,
`FastAPI`, `Django`, `PostgreSQL`, `Redis`, `Kafka`, `ZeroMQ`, `OpenTelemetry`, `OpAMP`,
`GitLab CI`, `GitHub Actions`, `scikit-learn`, `JavaScript`, `Claude Code`, `Gemini`, `Qdrant`,
`Lucene`, `Lucene Monitor`, `ANTLR`.

## Review protocol

1. Read the entire file/post first; understand the facts being stated.
2. Fix objective errors: typos (`singals` → `signals`), grammar, missing words, stray `&` → `and`,
   lower-case sentence starts, inconsistent punctuation/periods in parallel lists.
3. Tighten: split run-ons, cut repetition and filler, make bullets verb-first and parallel.
4. Normalize: spelling, tech names, role tags, casing, `Guardsix (formerly Logpoint)`.
5. **Never invent** facts, metrics, dates, products, tools or responsibilities. Keep technical
   claims exactly as strong as the author wrote them.
6. If a fix changes or interprets meaning (e.g. `logs and metrics` from `logs/monitor things`,
   moving `Claude Code` into a team list, choosing a role tag), list it under a short
   "please confirm" note in the final message.

## Before / after examples

- Before: `Involved as a core member in the requirement analysis, architecture design, UX design feedback, & security related discussion, planning`
  After: `Contributed to requirement analysis, architecture design, UX feedback, security reviews, and delivery planning as a core team member.`
- Before: `Active Development, integration, automation using tools like claude code, MR review`
  After: `Developed core console features and integrations, built automation with tools like Claude Code, and reviewed merge requests.`
- Before: `Agent Management Console or AMC in short manages the fleet of agents, thousands in number, running in the end devices.`
  After: `The Agent Management Console (AMC) manages a fleet of thousands of log-collection agents running on end devices.`
- Before: `Builds behavioural baselines for users, hosts and other entities, and raises anomalies when activity drifts from normal.`
  After: `Builds behavioral baselines for users, hosts and other entities, and flags anomalies when activity drifts from normal.`
