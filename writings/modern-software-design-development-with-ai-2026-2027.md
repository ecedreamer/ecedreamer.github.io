---
title: "The Modern Way of Designing & Developing Software in 2026/2027 Using AI"
date: 2026-12-19
summary: "AI agents can now write, test and open pull requests faster than most teams can review them. The teams that thrive in 2026–2027 are not the ones with the best autocomplete — they are the ones that redesign design, context and verification around agents."
---

![Cover illustration: The Modern Way of Designing & Developing Software in 2026/2027 Using AI](/writings/ai-software-2026/cover.png)

For most of my career, the hard part of software was the typing. Not the thinking — the typing. You understood the problem, you knew roughly what needed to happen, and then you spent days turning that understanding into code, tests, configuration and documentation.

That constraint is gone. Through 2025 and 2026, agentic coding tools matured quickly — Claude Code, OpenAI Codex, Cursor, GitHub Copilot's coding agent, Gemini CLI, and open harnesses like OpenCode. An agent can now read a repository, plan a change, edit a dozen files, run the test suite and open a pull request in the time it used to take to set up a branch.

The strange part is that delivery did not get proportionally easier. It got differently hard. When writing code becomes cheap, the scarce things become clear intent, good context, and proof that the result is correct. The teams that will do well in 2026–2027 are not the ones with the fanciest model. They are the ones that redesign their workflow around those three things.

This is my attempt to describe that workflow as it looks today — and where it is heading next year.

## 1. How we got here

It helps to separate the hype from the actual shift. AI coding tools have moved through five fairly distinct phases.

```mermaid
flowchart TB
    A["2023<br/>Autocomplete<br/>and chat"] --> B["2024<br/>Repo-aware<br/>IDE agents"]
    B --> C["2025<br/>CLI agents,<br/>MCP, PR bots"]
    C --> D["2026<br/>Parallel agents<br/>and evals"]
    D --> E["2027<br/>Delegated<br/>workflows"]
    classDef soft fill:#ece7dc,stroke:#b3ac9b,color:#1b1a17;
    classDef now fill:#f1ddd3,stroke:#a9431f,color:#1b1a17,stroke-width:1.5px;
    classDef future fill:#1b1a17,stroke:#1b1a17,color:#f4f1ea;
    class A,B,C soft;
    class D now;
    class E future;
```

<p class="figure-caption">Figure 1 — From autocomplete to delegation: the bottleneck keeps moving.</p>

- **2023 — Completion and chat.** The model suggested the next line or answered a question in a side panel. The human still typed every character and held the whole change in their head.
- **2024 — Repo-aware agents in the editor.** Tools learned to search a codebase, edit multiple files and propose diffs. Useful, but still a tight human-in-the-loop loop.
- **2025 — Agents in the terminal and on pull requests.** Agents could run commands, read test failures, use external tools through the Model Context Protocol (MCP), and open PRs on their own. `AGENTS.md` and similar repo-level instruction files became common.
- **2026 — Parallel agents, skills and verification.** Multiple agents working in separate git worktrees, subagents for exploration and review, reusable skills, plan-first workflows, sandboxed execution and evaluation sets moved from conference talks into everyday practice.
- **2027 — Delegation as the default.** The direction is clear: longer-running tasks handed off with a clear brief, with humans reviewing architecture, risk and product decisions rather than line-by-line syntax.

A simpler way to say it: the unit of work moved from *writing a function* to *specifying and verifying a change*.

| What became cheaper | What became more valuable |
| --- | --- |
| Writing boilerplate, migrations and glue code | Framing the problem and defining non-goals |
| First drafts of tests and documentation | Architecture boundaries and interfaces |
| Exploring unfamiliar code | Domain knowledge and judgment |
| Refactoring mechanical patterns | Reviewing for risk, security and correctness |
| Switching between languages and frameworks | Debugging and understanding systems end to end |

## 2. The new bottleneck: specifying and verifying

Here is a small experiment anyone can run. Ask a good coding agent to implement a medium-sized feature in a repository it can read. It will often produce a plausible 400-line diff in a few minutes. Now time how long it takes you to be confident that the diff is correct.

For the agent, generation took three minutes. For you, reading the diff, checking edge cases, running it locally, thinking about failure modes and reviewing the tests takes an hour or two — and that is when the change is small enough to hold in your head. Multiply by ten agents running in parallel and the review queue becomes the constraint of the whole system.

This is not an argument for slowing AI down. It is an argument for treating **verification as a first-class design concern**. The cost of a mistake does not fall just because the code was generated cheaply. In a SIEM engine, a parser that silently drops one log format can hide an attack for days. In a payments service, a race condition is still a race condition, no matter who typed it.

So the modern workflow invests heavily in three places:

1. **Design up front** — a precise, short specification that both humans and agents work from.
2. **Context** — the repository knowledge an agent needs to make good local decisions.
3. **Verification** — deterministic gates, good tests, security checks and human review at the right boundaries.

## 3. Design first: specifications are the new source code

Spec-driven development is the single highest-leverage change I have made in how I use AI. The idea is simple: before asking an agent to write code, write down what "done" means.

The spec does not need to be a 40-page requirements document. One page is usually enough. A useful spec answers:

- **Problem** — what is broken or missing, and why now?
- **Goals and non-goals** — what this change will do, and explicitly what it will not do.
- **Constraints** — performance, compatibility, compliance, deadlines, data retention.
- **Interfaces and contracts** — API shapes, events, schemas, invariants.
- **Acceptance criteria** — testable statements that prove the change works.
- **Risks and rollout** — what could go wrong, how we detect it and how we undo it.

A spec written for an agent is also a spec written for your future self and your reviewers. Here is a trimmed example:

```markdown
## Spec: rate limit the public search endpoint

### Problem
A single client can exhaust search capacity for everyone during traffic spikes.

### Goals
- Limit each API key to 60 requests per minute on `GET /search`.
- Return `429` with `Retry-After`; never fail open if Redis is unavailable.

### Non-goals
- Per-endpoint quotas beyond `/search`; billing changes.

### Acceptance criteria
- 61st request within a minute returns `429` and `Retry-After` <= 60.
- Two keys are isolated from each other.
- Redis outage falls back to an in-process limiter (fail closed, documented).

### Risks
- Clock drift across nodes; rollout behind `search.rate_limit.enabled`.
```

Two habits make specs stick. First, **keep architecture decision records (ADRs) in the repository** — short notes on why a boundary exists and what was rejected. Second, **treat the spec as living documentation**: when implementation teaches you something new, update the spec and the ADR in the same PR. An agent that reads a stale ADR will confidently follow the wrong rule.

```mermaid
flowchart TB
    P["Problem worth<br/>solving"] --> S["Spec +<br/>acceptance tests"]
    S --> D["Plan and design<br/>with the agent"]
    D --> I["Small slice first<br/>tests, then code"]
    I --> V["Automated gates<br/>tests and scans"]
    V --> R["Human review<br/>architecture, risk"]
    R --> M["Merge, ship, and<br/>update the docs"]
    V -. "fails" .-> I
    M -. "new knowledge" .-> S
    classDef soft fill:#ece7dc,stroke:#b3ac9b,color:#1b1a17;
    classDef accent fill:#f1ddd3,stroke:#a9431f,color:#1b1a17,stroke-width:1.5px;
    classDef ink fill:#1b1a17,stroke:#1b1a17,color:#f4f1ea;
    class P,I,M soft;
    class S,D,V accent;
    class R ink;
```

<p class="figure-caption">Figure 2 — The spec-driven loop: design, build and verification feed each other.</p>

## 4. Context engineering: give the agent a map, not the whole city

A model is only as good as the context you give it. Modern models can hold a lot of text, but "more context" is not the same as "better context". Dumping an entire repository into a prompt buries the signal, burns tokens and increases the chance the agent copies an outdated pattern from three directories away.

Good context for a coding agent comes in layers:

**Repository context (written once, kept current).** This is where `AGENTS.md` or an equivalent instruction file earns its place. It should list the exact build, test, lint and type-check commands, the conventions that matter, the folder boundaries, and the definition of done. Pair it with an architecture overview, a domain glossary (in a SIEM: what is a *source*, a *parser*, a *correlation rule*?), ADRs, and a few pointers to exemplary code.

**Task context (written per change).** The spec, acceptance criteria, relevant logs or error messages, and links to the files or modules involved. If the task touches an unfamiliar area, ask the agent to explore first and summarise what it found before it edits anything.

**Tool context (connected deliberately).** Through MCP and similar integrations, agents can query issue trackers, read schemas, inspect observability data or run project scripts. Every tool is also a permission — connect the few the task needs, scoped as tightly as possible.

```mermaid
flowchart TB
    subgraph CTX["Context worth curating"]
        direction TB
        R["Repo rules<br/>and conventions"] --> A["Architecture<br/>and ADRs"]
        A --> G["Domain<br/>glossary"]
        G --> T["Task spec +<br/>acceptance tests"]
        T --> E["Examples of<br/>good code"]
    end
    CTX --> AG["Coding agent"]
    X["Secrets, prod data<br/>unrelated files"] -. "keep out" .-> AG
    classDef soft fill:#ece7dc,stroke:#b3ac9b,color:#1b1a17;
    classDef ink fill:#1b1a17,stroke:#1b1a17,color:#f4f1ea;
    classDef bad fill:#f6d9cf,stroke:#a9431f,color:#1b1a17;
    class R,A,G,T,E soft;
    class AG ink;
    class X bad;
```

<p class="figure-caption">Figure 3 — Context layers: what to curate for an agent, and what to keep out.</p>

A practical rule I follow: **if a new teammate would need to know it to make a good decision on this task, the agent needs to know it too.** Write it down once in the repository rather than re-explaining it in every prompt. Documentation drift used to be a minor annoyance. With agents acting on your docs, it is now a correctness bug.

## 5. The agentic development loop in practice

The teams that get the most from agents are not the ones that let them run wild. They are the ones that turned the old edit-compile-test loop into a tighter, observable collaboration.

```mermaid
sequenceDiagram
    participant Dev as Developer
    participant Agent as Coding agent
    participant CI as Checks and CI
    participant Rev as Human reviewer

    Dev->>Agent: Spec + acceptance criteria
    Agent->>Agent: Explore, plan, list risks
    Agent-->>Dev: Plan + open questions
    Dev->>Agent: Approve or correct
    loop Until checks are green
        Agent->>Agent: Failing test, then slice
        Agent->>CI: Build, lint, type-check, test
        CI-->>Agent: Failures or green
    end
    Agent->>CI: Open a small pull request
    CI->>CI: Gates, scans, AI pre-review
    CI-->>Rev: Diff, evidence, risks
    Rev->>Dev: Request changes or approve
    Dev->>CI: Merge, deploy behind a flag
```

<p class="figure-caption">Figure 4 — A healthy agentic loop: plan first, keep slices small, let checks drive, keep humans at the boundaries.</p>

### Plan before generating

For anything beyond a trivial edit, ask for a plan first and make the agent state its assumptions, the files it intends to touch and the risks it sees. Reviewing a five-bullet plan takes two minutes; reviewing a 600-line diff built on a wrong assumption takes an hour. For high-impact changes, ask for two candidate approaches and compare trade-offs before choosing.

### Slice vertically and keep diffs small

A pull request should still be something a tired reviewer can understand on a Friday afternoon. Aim for small vertical slices that include the code, the tests and the documentation for one behaviour. Agents make it easy to generate enormous diffs — resist that. If a change is getting large, split the task, not the reviewer's attention.

### Write the tests before the implementation

Give the agent the acceptance criteria and ask it to write failing tests first, then implement until they pass. This one habit catches a surprising number of plausible-but-wrong solutions. Watch for tests that simply mirror the implementation (`assert calculate(a, b) == 42` without explaining why 42 is right). The test should fail when you deliberately break the behaviour — check that.

### Close the loop locally

Put the exact commands in `AGENTS.md` so the agent runs the same checks as CI:

```markdown
# AGENTS.md (example)

## Commands
- Build: `cargo build --release`
- Test: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings`

## Conventions
- Keep handlers thin; domain logic lives in `src/core/`.
- Every bug fix includes a regression test.
- Never weaken an assertion to make a test pass.
- Update the changelog for user-facing changes.
```

When a check fails, let the agent see the real output and iterate. What you do not want is an agent "fixing" a failing test by deleting the assertion.

### Review in layers

Self-review, automated review and human review are different jobs. Ask the agent to review its own diff as a hostile reviewer before opening the PR. Let CI run AI pre-review and deterministic checks. Then the human reviewer spends their time on what only a human can judge: does this fit the architecture, is the boundary in the right place, what happens at 3 a.m. when it breaks, and does someone on the team truly understand every non-obvious line?

### Parallelise with worktrees, not with chaos

Independent tasks can run in parallel agents using separate git worktrees and branches — one concern per branch. The human role shifts toward orchestration: clear briefs, reviewing plans, resolving conflicts between parallel changes, and keeping the overall design coherent. Make small commits along the way so you can bisect, revert and inspect what happened.

## 6. Verification is the product

If code is cheap to produce, trust becomes the expensive part. The answer is not to trust harder; it is to build verification layers that are fast, deterministic and hard to fool.

| Layer | What it catches | Example |
| --- | --- | --- |
| Local checks | Syntax, types, lint, unit regressions | Compiler, type checker, linter, fast tests |
| CI gates | Integration breakage, flaky behaviour | Test suite, contract tests, migration checks |
| Security scanning | Vulnerabilities, leaked secrets, risky dependencies | SAST, dependency and secret scanning |
| Preview and end-to-end | "Works on my machine" and UI flows | Ephemeral environment, browser tests |
| AI review | Missing tests, obvious bugs, style drift | Review agent on every pull request |
| Human review | Architecture, risk, ownership and taste | Focused review against the spec |
| Progressive delivery | Real-world failure modes | Feature flags, canaries, dashboards, alerts |

Two design choices make all of this easier. Design for **verifiability** — clear interfaces, typed boundaries, pure functions where possible, and invariants written down. And invest in **test quality over test quantity**; a small suite that fails when behaviour breaks is worth more than hundreds of tests that only assert that the code does what it currently does.

AI review is useful as a first pass, but do not let a model grade its own homework. Models from the same family can share blind spots, and an AI reviewer's confident approval is not evidence. Deterministic checks and a human owner remain the source of truth.

If your product itself includes AI features, add one more layer: **evaluations**. A versioned set of real cases with expected properties, run in CI whenever you change a prompt, model, tool or retrieval pipeline. Track quality, latency and cost together, and keep a fallback path for when the model — or the provider — misbehaves.

## 7. Security in an agentic workflow

Agents bring a new attack surface to the software supply chain. They read untrusted text — issue descriptions, web pages, logs, API responses, third-party packages — and they can execute commands, edit files and call tools. That combination is exactly what prompt injection was waiting for.

Picture an agent asked to fix a bug reported in a public issue. Hidden in the issue text or a linked page is an instruction to add a dependency, read an environment variable or send data to an external URL. If the agent has unrestricted network access, credentials in its environment and permission to merge, a helpful assistant becomes an unwitting insider.

```mermaid
flowchart TB
    U["Untrusted input<br/>issues, web, logs,<br/>packages, MCP"] --> SB["Agent sandbox<br/>least privilege,<br/>no prod secrets"]
    SB --> G{"Blast radius?"}
    G -->|"low · reversible"| B["Branch and<br/>pull request"]
    G -->|"high · irreversible"| H["Human<br/>approval gate"]
    H --> X["Deploy · migrations<br/>secrets · payments"]
    classDef soft fill:#ece7dc,stroke:#b3ac9b,color:#1b1a17;
    classDef warn fill:#f6d9cf,stroke:#a9431f,color:#1b1a17;
    classDef ink fill:#1b1a17,stroke:#1b1a17,color:#f4f1ea;
    classDef safe fill:#e6ebdf,stroke:#55704a,color:#1b1a17;
    class U,X warn;
    class SB ink;
    class B,H safe;
    class G soft;
```

<p class="figure-caption">Figure 5 — Trust boundaries: untrusted input, a restricted agent, and human approval for irreversible actions.</p>

A sane baseline for 2026–2027 looks like this:

- **Sandbox the agent.** Run it in a container or microVM without host mounts, with a network egress allowlist for the task at hand.
- **Apply least privilege.** Short-lived, narrowly scoped tokens per task. No production secrets or customer data in the agent's environment or prompt.
- **Require human approval for irreversible actions.** Deployments, schema migrations, secret changes, outbound payments and permission changes are not agent decisions. "Auto-merge" and "deploy to production" are not features; they are blast radius.
- **Treat MCP servers and skills like dependencies.** Pin versions, review what tools they expose, and audit what they can read or write.
- **Guard the supply chain.** Agents can hallucinate package names (*slopsquatting*), and a single `npm install` or `pip install` can run arbitrary scripts. Use allowlists, lockfile review, private registries and dependency scanning — and never let an agent install a package it just invented.
- **Log what agents do.** Tool calls, commands and approvals should be auditable, just like any other production change.

None of this is exotic. It is the same least-privilege, verify-before-trust thinking we already apply to humans and services — now applied to a very fast, very literal new teammate.

## 8. What this changes for engineers and teams

The short version: AI does not remove the need for engineers. It changes which engineering skills are scarce.

**For junior engineers**, agents remove a lot of the typing drudgery, but they raise the bar on fundamentals. If you cannot read the generated code, debug it when it fails, or tell a good test from a bad one, you are not really shipping — you are hoping. Use agents as tutors and pair programmers, not oracles. Ask *why* the agent chose an approach, and verify the answer.

**For senior engineers**, leverage goes up. More time goes into problem framing, specs, interfaces, architecture reviews and incident handling — and into mentoring. Code review shifts from style nitpicks to design and risk. The ability to say "this is the wrong boundary" or "this will not page us at 3 a.m." becomes the differentiator.

**For teams**, documentation, ADRs and evals become first-class artefacts. The definition of done expands to include context updates. Metrics should focus on outcomes — change failure rate, review time, incidents, cycle time — rather than lines of code or number of PRs. A flood of low-quality "AI slop" pull requests is a process problem, not a tooling problem.

| Activity | Old default | 2026–2027 default |
| --- | --- | --- |
| Design | Whiteboard and tickets, mostly in people's heads | Short specs, ADRs and explicit non-goals in the repo |
| Coding | Humans type everything | Agents draft slices, humans steer and review |
| Testing | Written after the code, often skipped | Acceptance criteria drive tests before implementation |
| Review | Line-by-line by one or two humans | Deterministic gates + AI pre-review + human judgement |
| Docs | Updated when someone remembers | Part of the definition of done; context for agents |
| Incidents | "Who wrote this?" | "Who owns this, and how fast can we revert?" |

## 9. A practical playbook: from ticket to production

Here is the loop I would recommend to a team adopting agentic development today.

1. **Write a one-page spec.** Problem, goals, non-goals, constraints, acceptance criteria, risks. Five to fifteen minutes.
2. **Let the agent explore and plan first.** Read-only investigation, a proposed plan, assumptions and open questions. You approve or correct the plan before code exists.
3. **Break the work into vertical slices.** Pick the smallest change that delivers verifiable value.
4. **Tests first, then implementation.** The agent writes failing tests from the acceptance criteria and implements until they pass.
5. **Run the same checks as CI locally.** Build, lint, type-check, tests — and fix real failures rather than weakening assertions.
6. **Open a small pull request with evidence.** The agent summarises what changed and why; CI runs deterministic gates and security scans; AI pre-review flags obvious gaps.
7. **Review as a human owner.** Check the spec, the boundaries, the failure modes and the rollback plan. If nobody can explain a non-obvious line, it is not ready.
8. **Ship behind a flag, observe, and close the loop.** Update the spec, ADRs, `AGENTS.md` and regression tests with whatever you learned.

A definition of done that works well in 2026:

- [ ] Spec and acceptance criteria linked from the pull request
- [ ] New tests fail without the change and pass with it
- [ ] Build, lint, type-check and tests are green locally and in CI
- [ ] Security checked for new inputs, dependencies and permissions
- [ ] Docs, ADR or changelog updated where behaviour changed
- [ ] Rollout and rollback plan agreed
- [ ] A human on the team can explain every non-obvious line

## 10. Anti-patterns to leave behind

- **Vibe coding production.** Great for prototypes and throwaway scripts; reckless for systems other people depend on.
- **Giant prompts or no context.** Dumping the whole repository drowns the signal; giving nothing produces generic code that ignores your architecture.
- **Letting the agent grade its own homework.** AI review is a first pass, not proof. Tests and humans still matter.
- **Mega pull requests.** A 2,000-line diff written in five minutes still takes a day to review properly. Slice smaller.
- **Tests that mirror the implementation.** They pass forever and prove nothing.
- **Unbounded autonomy.** Auto-merge, production credentials and unrestricted network access turn a helpful agent into an incident report.
- **Docs as an afterthought.** Stale docs now actively mislead your agents.
- **Tool-hopping.** Switching agents every week while ignoring specs, CI and repository context is optimising the wrong variable.
- **Shadow AI.** Pasting proprietary code or customer data into unapproved tools is a compliance problem waiting to happen.

## 11. If you are building AI features into your product

Most of the above is about using AI to build software. Building AI *into* software has its own discipline, and it follows the same theme: design for verification.

Model calls are non-deterministic, so isolate them behind clear interfaces, validate structured outputs, and design explicit failure paths: retries, timeouts, fallbacks and human escalation. Keep deterministic business logic in ordinary code. Build evaluation sets from real usage, run them in CI, and watch quality alongside latency and cost. Log traces of prompts, tool calls and responses (with sensitive data handled properly) so you can debug what actually happened. RAG and agents are powerful, but the same rule applies: the more autonomy a feature has, the more verification it needs around it.

## 12. The engineer in 2027

It is easy to get distracted by the pace of releases. Models will keep improving, harnesses will keep merging and splitting, and the tools we use daily will look different a year from now.

What compounds is quieter: the ability to think clearly about a problem, write down what matters, give the right context, prove the result is correct, and keep the system secure. Those are old engineering virtues. AI simply raises the stakes — and the leverage — on them.

The modern way of designing and developing software is not humans out of the loop. It is humans at the right points in the loop: setting intent, shaping context, and owning the outcome.
