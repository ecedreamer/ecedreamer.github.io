# Mermaid diagrams on this site

Rendering stack:

- `src/components/mermaid_loader.rs` (mounted on every post with `key: "{post.slug}"`) swaps
  `pre > code.language-mermaid` into `div.mermaid`, injects `<script src="/vendor/mermaid.min.js">`
  once, and runs Mermaid 13 with `theme: 'classic'`, `startOnLoad: false`,
  `securityLevel: 'strict'`.
- `public/styles.css` themes diagrams via Mermaid 13 `--mermaid-*` CSS custom properties on
  `.post-body div.mermaid`, overrides Mermaid's categorical actor/cluster colours, and hides the
  raw code block until `is-rendered`.
- After rendering, SVGs keep their natural `viewBox` size (no downscaling) inside a horizontally
  scrollable box. On viewports ≥ 1100 px the diagram box and caption extend 230 px to the right of
  the 760 px article column, so diagrams up to ~988 px wide fit without scrolling. On mobile, wide
  diagrams scroll inside the box (the page itself never overflows).
- The caption right after the diagram (`p.figure-caption`) becomes the SVG `aria-label`.

## Palette classes (copy into each diagram)

```mermaid
classDef soft fill:#ece7dc,stroke:#b3ac9b,color:#1b1a17;
classDef accent fill:#f1ddd3,stroke:#a9431f,color:#1b1a17,stroke-width:1.5px;
classDef ink fill:#1b1a17,stroke:#1b1a17,color:#f4f1ea;
classDef warn fill:#f6d9cf,stroke:#a9431f,color:#1b1a17;
classDef safe fill:#e6ebdf,stroke:#55704a,color:#1b1a17;
```

Apply with `class A,B soft; class C accent; class D ink;` etc. Use `accent` for key stages, `ink`
for the human/agent anchor step, `warn` for untrusted/risky items, `safe` for approval/low-risk
steps, `soft` for everything else. Edges, cluster boxes and text colours are already themed.

## Tested diagram patterns

**Timeline / evolution chain (vertical, fits mobile without scrolling):**

```mermaid
flowchart TB
    A["2023<br/>Autocomplete<br/>and chat"] --> B["2024<br/>Repo-aware<br/>IDE agents"]
    B --> C["2025<br/>CLI agents,<br/>MCP, PR bots"]
    C --> D["2026<br/>Parallel agents<br/>and evals"]
    D --> E["2027<br/>Delegated<br/>workflows"]
    classDef soft fill:#ece7dc,stroke:#b3ac9b,color:#1b1a17;
    classDef accent fill:#f1ddd3,stroke:#a9431f,color:#1b1a17,stroke-width:1.5px;
    classDef ink fill:#1b1a17,stroke:#1b1a17,color:#f4f1ea;
    class A,B,C soft;
    class D accent;
    class E ink;
```

**Loop with feedback edges:**

```mermaid
flowchart TB
    P["Problem worth<br/>solving"] --> S["Spec +<br/>acceptance tests"]
    S --> V["Automated gates<br/>tests and scans"]
    V --> R["Human review<br/>architecture, risk"]
    V -. "fails" .-> S
    R -. "new knowledge" .-> S
```

- Edge labels: use `-. "label" .->` or `-->|"label"|`.
- Subgraph title: `subgraph NAME["Title"]` … `end`; style it with CSS (already paper-toned).

**Sequence diagram (max 4 participants, short messages):**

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
    CI-->>Rev: Diff, evidence, risks
    Rev->>Dev: Request changes or approve
    Dev->>CI: Merge, deploy behind a flag
```

Use `participant` (boxes), not `actor` (stick figures). Four participants with short messages
produce a ~946 px wide diagram — it fits desktop and scrolls horizontally on phones.

## Mermaid 13 quirks that bit us

- **Theme is set globally to `classic`.** `theme: 'base'` ignored our variables in v13; colours are
  controlled by CSS custom properties in `public/styles.css` + `classDef`s in the diagram. Don't
  add frontmatter config or `%%{init}%%`.
- **Node text wraps aggressively** (around 150–200 px). Write explicit `<br/>` breaks and keep
  each line ≤ ~18 characters ("Parallel agents," wrapped as `Parallel` / `agents,`; "Repo-aware"
  broke after the hyphen). Avoid automatic wrapping.
- **`flowchart LR` gets wide quickly.** Five nodes LR was ~976 px; prefer `TB` for timelines and
  processes. LR is fine for 2–3 short nodes.
- **Subgraphs with `direction LR` and external edges** may still stack nodes vertically in v13 —
  prefer single flow lines or simple subgraphs.
- **SVG elements get `class="mermaid ..."`** in v13; the site's CSS targets `div.mermaid` (not
  `.mermaid`) so the SVG is not hidden.
- **Sequence actor/cluster colours** from Mermaid's categorical palette are overridden in CSS
  (`rect.actor`, `.actor-line`, `.cluster rect`) — if a new diagram type shows off-palette
  colours, override via `--mermaid-*` or a scoped CSS rule in `public/styles.css`.
- **Do not set `useMaxWidth: true`** — `MermaidLoader` keeps natural `viewBox` dimensions and
  strips the height attribute; changing that shrinks text on phones into illegibility.
- Tested types: `flowchart` (TB/LR), `sequenceDiagram`. Other types (timeline, stateDiagram,
  erDiagram, etc.) work through Mermaid but check the rendered size/colours on desktop and mobile
  before shipping; avoid diagrams needing network, icons or extra fonts.

## Errors and accessibility

- Failure mode: container gets class `is-error` (shows raw diagram source) and console logs
  `Mermaid rendering failed`. Check the code fence for syntax errors (unbalanced quotes/brackets,
  reserved words like `end` as a bare node id outside quotes).
- Every diagram should have a caption paragraph right below it:
  `<p class="figure-caption">Figure N — Caption.</p>` (blank lines around). The JS sets
  `role="img"` and `aria-label` from that caption; without a caption the label falls back to
  "Diagram".
- Task list checkboxes and figure captions/alt text are handled automatically; keep meaningful
  image alt text (`![Cover illustration: …]`, `![alt text]`).
