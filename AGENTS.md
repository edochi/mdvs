# AGENTS.md

Guidance for AI coding agents working in this repository. This is the only
instruction file: do not add a `CLAUDE.md`, because Claude Code would read it
instead of this one. It holds rules and pointers, not summaries of the system.

## Project

mdvs (Markdown Validation & Search) is a Rust CLI that treats markdown
directories as databases: schema inference, frontmatter validation, and
semantic, full-text and hybrid search with SQL filtering. Single binary, no
external services. People install it from crates.io and GitHub releases.

The project wiki, `wiki/`, is the authority on the design:

- [`wiki/README.md`](wiki/README.md): how far to trust a page, and where a new
  one goes.
- [`wiki/spec/architecture.md`](wiki/spec/architecture.md): the module map, the
  data pipeline and the key types.
- `wiki/spec/commands/`: one page per CLI command.
- `wiki/spec/components/`: inference, storage, search, output, scaffolding.
- `wiki/spec/<area>/`: how the whole system handles one concern (`delivery`,
  `observability`, `testing`).
- `wiki/log/`: the daily decision log. Read the last few days before starting.

Outside the wiki:

- `book/`: the user documentation (an mdBook), derived from the wiki. Never use
  it as a source for the design.
- `docs/conventions/`: how Rust code and wiki pages are written here.
- `docs/spec/`: the archive of old specs and TODOs. History, not current design.
- `example_kb/`: the fixture vault that commands, tests and the book run on.

## Work tracking

Work items are GitHub issues of `edochi/mdvs`, on a project board. Read and
change them with `gh`, as the `issue` skill says. An agent takes an item as far
as an open pull request; only the user marks it done.

## Architectural Invariants

These survive across refactors; reach for them when in doubt:

- **Enum dispatch, no `dyn Trait`.** Backends, embedders, value stages,
  constraint kinds, search modes, outcomes are all enums with exhaustive
  matches. Adding a variant must update every match.
- **Two layers.** Validation (`init` / `update` / `check`) needs no embedding
  model. Search (`build` / `search`) needs the model + the Lance index in
  `.mdvs/`. Validation must stand alone.
- **Strict types.** `FieldType::String` rejects bools and numbers. Coercion is
  the preprocessor pipeline's job (`[[fields.field]].preprocess`), not the
  schema's.
- **Single source of truth.** `mdvs.toml` is the schema (committed); `.mdvs/` is
  build state (gitignored, recreatable). No lock file.
- **Build includes check.** Validation runs before embedding; violations abort
  the build.
- **No interactive prompts.** Every flow is config-driven until 1.0.

## Workflow rules

- **Branch before the first edit.** Never edit on `main`, commit to it or push
  to it.
- **Commit and push freely on a work branch**, for work the user asked for,
  without asking each time. The `commit` skill has the format: conventional
  commits, checked by cocogitto.
- **Never merge a pull request unless the user explicitly asks** for that merge.
  Reviewing and merging is their gate. Merge commits, not squash.
- **Releases** follow the `release` skill, and only when the user asks.
- **Non-trivial changes go through the `wave` skill**: design, one implementor,
  independent review, with the user deciding at each stop. One writer at a time;
  read-only investigation can run in parallel.
- **Write decisions down as they are made**, in the same turn, in today's log
  (`wiki/log/YYYY-MM-DD.md`; the `log` skill), with the reasons and the user's
  own words. Hooks remind you; do not wait for them.
- **Recommend with sources.** A proposal says what it is, why, what it is based
  on, and what it assumes. Open-source tools by default.
- **Agent output is a hypothesis.** Before acting on a subagent's claim (a
  `file:line`, an API signature), read the real file.
- **Prove "pre-existing".** Reproduce a failure on the untouched baseline before
  calling it old.
- **Find the cause before the fix.** Have a command that reproduces a bug before
  changing code.
- **Keep production in view.** The `readiness` skill holds the aspects of a
  product to consider. When a change touches one nobody has examined, say so.
- **No project scaffolding in code.** No issue numbers, wave names or spec
  sections in code or comments. Comments describe what the code does,
  timelessly.

## Documentation rules

- **The wiki changes with the code.** A change to code under a page's `covers`
  updates that page in the same change. `verified_at` moves only when the page
  has been compared with the code at that commit.
- **One definition per term, struct or policy.** Link to it everywhere else.
- **Dated records stay dated.** Write "as of <date>", never "currently".
- **Never set `created` or `updated` by hand**: the pre-commit hook does.
- **Mermaid for diagrams**, never ASCII art. Relative Markdown links, never
  `[[wikilinks]]`.

## Markdown conventions

- **Hard-wrap at 80 columns.** Don't wrap by hand — `just fmt-md` does it, and
  the `pre-commit` hook enforces it. Tables, code fences, headings and long URLs
  are left over-length by design. Paths in `.prettierignore` are exempt.
- **Setup:** `uv tool install pre-commit && pre-commit install` (`uv tool`, not
  `uvx` — the hook bakes in the interpreter path).
- Don't reference scratch or gitignored folders in committed markdown files —
  keep references in committed docs limited to paths that survive a fresh clone.

## Conventions (rust)

- [`docs/conventions/rust.md`](docs/conventions/rust.md): the rules.
- [`docs/conventions/rust-examples.md`](docs/conventions/rust-examples.md): bad
  and good code for the rules agents have broken before.

Every agent that designs, writes or reviews Rust code here reads both first.

## Verification

Run `just` for the index of recipes. After every code change, from the
repository root:

1. `just gate`: the wiki checks, the structural lint, the Markdown format, and
   `just rust-gate` (rustfmt, clippy, cargo-deny, tests, a locked check). CI
   runs the same recipe.
2. If the change touched code under a page's `covers`, `just wiki-stale main`
   lists the pages to re-check.
3. If it touched the embedder, `just e2e` runs the real-model tests (it
   downloads the model). CI runs them every night.

Never present a narrower command as the full gate. If a check cannot run, say
so.

- **Use the recipes, not bare cargo.** They carry `--features testing-mocks`
  (the deterministic `MockEmbedder`, off in production binaries), the pinned
  nightly for rustfmt, and the memory guard. A hook refuses a cargo build or
  test without a timeout, in the background, or outside the guard.
- **Zero tests is not success.** Read the count.
- **A pipe hides the exit code.** Redirect to a file and check `$?`.

**Setup, once:** `gh extension install github/gh-stack`,
`uv tool install rust-just ast-grep-cli pre-commit` (one command each),
`cargo install --locked cargo-deny cocogitto`,
`rustup toolchain install $(cat rustfmt-toolchain) --profile minimal --component rustfmt`,
`lychee`, `protoc`, Node for prettier, a released `mdvs`, then
`pre-commit install`.

## mdvs knowledge base

This project uses [mdvs](https://github.com/edochi/mdvs) to manage the markdown
knowledge base in `wiki/`, with a schema defined in `wiki/mdvs.toml`. When
working with files in this KB:

- **Prefer `mdvs search "<query>" wiki` over `Grep` / `Glob` for semantic
  lookups.** mdvs runs semantic / hybrid / SQL-filtered search over the KB —
  usually a better fit than literal pattern matching for finding notes by
  meaning. Filter by frontmatter with `--where "field = 'value'"` and pick the
  mode with `--mode semantic|fulltext|hybrid`.
- **`mdvs check wiki` validates frontmatter against the schema.** A
  `PostToolUse` hook may surface violations to you automatically as a markdown
  block under `additionalContext` in the hook output. Treat that block as **a
  warning, not a block** — the agent's edit already landed; the warning is for
  you to act on next.
- **When a violation reaches you, decide:**
  1. **Mistake** (a typo, the wrong type by accident, a dropped required field)
     → fix the file in the next turn.
  2. **Intentional deviation** (the KB is evolving, a category genuinely needs a
     new variant, a field is shifting type) → surface the deviation to the user
     and propose updating `wiki/mdvs.toml` to absorb the change. **Do not
     silently fix the file**; the user decides whether the schema or the file is
     wrong.

The schema is meant to evolve with the KB. Enforcement follows the KB's shape,
it does not freeze it. Whenever you propose a schema update, also explain _why_
— which file(s) drove the change and what convention the user might want to
standardise on.

Full mdvs documentation: <https://edochi.github.io/mdvs/>.
