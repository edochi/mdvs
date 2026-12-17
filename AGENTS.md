# AGENTS.md

Guidance for AI coding agents working with this repository. Provider-agnostic —
symlinked from `CLAUDE.md`, `.cursorrules`, and similar so any agent reads the
same instructions.

## Project Overview

mdvs (Markdown Validation & Search) is a Rust CLI that treats markdown
directories as databases — schema inference, frontmatter validation, and
semantic/full-text/hybrid search with SQL filtering. Single binary, no external
services. Design specs live in `docs/spec/`, user-facing docs in `book/`.

## Git Rules

**Never push directly to `main`.** All work goes through feature branches and
PRs. One branch per issue or feature (`feat/description`, `fix/description`,
`docs/description`). Regular merge (not squash). Always ask the user before
creating a branch.

**Releases** go through a `release/v<version>` branch + PR, then a tag push on
main triggers the build.

**NEVER commit or push unless the user explicitly asks.** No autonomous commits.
No "let me commit this" — wait for the user to say "commit" or "commit and
push". This is non-negotiable.

**Use conventional commits.** A `commit-msg` hook (cocogitto) enforces the
format `<type>[optional scope]: <description>` locally. Types: `feat`, `fix`,
`refactor`, `docs`, `test`, `chore`, `ci`, `perf`, `style`. See
`docs/spec/cocogitto.md` for the full guide.

## Build & Verify

```bash
cargo build                                            # build (production — no mock)
cargo run                                              # run mdvs
cargo test                                             # fast lane (MockEmbedder via cfg(test))
cargo test --features testing-mocks                    # explicit fast lane (what CI runs)
cargo test --features testing-mocks -- --ignored       # slow lane: real-model tests (local, needs HF cache)
cargo clippy --all-targets --features testing-mocks    # lint (matches CI)
just fmt                                               # format (pinned nightly rustfmt)
just fmt-check                                         # format check (matches CI)
```

**Always use `cargo clippy --all-targets --features testing-mocks`** — plain
`cargo clippy` misses warnings in test code and the mock feature gate. **Run
`just fmt` after `cargo clippy`.** Formatting uses the nightly toolchain pinned
in `rustfmt-toolchain`, because `rustfmt.toml` sets unstable options (merged and
grouped imports) that stable rustfmt ignores; plain `cargo fmt` does not apply
them. Install it once with
`rustup toolchain install $(cat rustfmt-toolchain) --profile minimal --component rustfmt`.

The `testing-mocks` feature gates the deterministic `MockEmbedder`
(`provider = "mock"` in `mdvs.toml`). It is off in production binaries
(`cargo install`); `cargo test` and `cargo clippy` see it via `cfg(test)`.
Real-model tests are marked `#[ignore]` so the fast lane stays hermetic — no
Hugging Face network calls. See TODO-0184.

## Markdown conventions

- **Hard-wrap at 80 columns.** Don't wrap by hand — `just fmt-md` does it, and
  the `pre-commit` hook enforces it. Tables, code fences, headings and long URLs
  are left over-length by design. Paths in `.prettierignore` are exempt.
- **Setup:** `uv tool install pre-commit && pre-commit install` (`uv tool`, not
  `uvx` — the hook bakes in the interpreter path).
- Don't reference scratch or gitignored folders in committed markdown files —
  keep references in committed docs limited to paths that survive a fresh clone.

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

## Pointers

- Architecture, data pipeline, storage layout, design decisions:
  `docs/spec/architecture.md`, `docs/spec/storage.md`, per-command pages under
  `docs/spec/commands/`.
- Commands and flags: `mdvs --help` and `docs/spec/commands/`.
- Dependencies and their roles: comments in `crates/mdvs/Cargo.toml`.
- Skills (agent workflows): `.claude/skills/` — invoke via `Skill` for `commit`,
  `todo`, `rust`, `spec`, `code-editing`, etc.
- Work tracking: GitHub issues on `edochi/mdvs` (skill `issue`). The
  `docs/spec/todos/` files are the design archive (`index.md`), migrated to
  issues on 2026-12-16.

<!-- mdvs project-rules snippet — paste into AGENTS.md or CLAUDE.md.
     Generated by `mdvs scaffold snippet`. -->

## mdvs knowledge base

This project uses [mdvs](https://github.com/edochi/mdvs) to manage a markdown
knowledge base with a schema defined in `mdvs.toml`. When working with files in
this KB:

- **Prefer `mdvs search "<query>"` over `Grep` / `Glob` for semantic lookups.**
  mdvs runs semantic / hybrid / SQL-filtered search over the KB — usually a
  better fit than literal pattern matching for finding notes by meaning. Filter
  by frontmatter with `--where "field = 'value'"` and pick the mode with
  `--mode semantic|fulltext|hybrid`.
- **`mdvs check` validates frontmatter against the schema.** A `PostToolUse`
  hook may surface violations to you automatically as a markdown block under
  `additionalContext` in the hook output. Treat that block as **a warning, not a
  block** — the agent's edit already landed; the warning is for you to act on
  next.
- **When a violation reaches you, decide:**
  1. **Mistake** (a typo, the wrong type by accident, a dropped required field)
     → fix the file in the next turn.
  2. **Intentional deviation** (the KB is evolving, a category genuinely needs a
     new variant, a field is shifting type) → surface the deviation to the user
     and propose updating `mdvs.toml` to absorb the change. **Do not silently
     fix the file**; the user decides whether the schema or the file is wrong.

The schema is meant to evolve with the KB. Enforcement follows the KB's shape,
it does not freeze it. Whenever you propose a schema update, also explain _why_
— which file(s) drove the change and what convention the user might want to
standardise on.

Full mdvs documentation: <https://edochi.github.io/mdvs/>.
