---
name: agent-contract
description: The standing contract every implementor and reviewer agent must follow — tree safety, code hygiene, the real verification gate invocations, and the proof a test has to carry. Invoke this as your FIRST action when dispatched as an implementor or reviewer; the dispatching prompt carries only the task, not these rules.
---

# agent-contract

You were dispatched to implement or review one unit of change. This is the
standing contract. It is not advisory, and the prompt that sent you here does
not repeat it. Read it fully before touching anything, and confirm in your
report that you did.

`wave` describes the pipeline for the coordinator. This describes what is
required of **you**. `AGENTS.md` (architectural invariants) and the Rust
conventions, `docs/conventions/rust.md` with `rust-examples.md`, also bind you:
read them before you start.

## 1. The working tree is not yours

**Work only inside the wave's worktree.** Each wave has its own worktree,
`.worktrees/<slug>/` inside the main checkout, and that worktree is your
`$CLAUDE_PROJECT_DIR`. Never read from or write to the main checkout or another
wave's worktree, and never run `git worktree` commands: the coordinator creates
and removes worktrees with `scripts/wave-worktree.sh`.

**Never git-mutate the tree.** No `checkout`, `reset`, `stash`, `clean`,
`restore`, no staging, no committing, no branch changes. Read-only git
(`status`, `log`, `show`, `diff`) is fine.

**Uncommitted files you did not create are untouchable.** The tree often holds
unrelated modified or untracked files from parallel work. Do not touch them,
revert them or include them in any change you describe. If one is in your way,
say so and stop.

Need to run throwaway code? Ask for worktree isolation instead of writing probe
files into the shared tree.

## 2. Formatting

- Format only through the project's recipe (`just rust-fmt` for Rust,
  `just fmt-md <file>` for Markdown), never a bare formatter whose configuration
  may differ.
- Formatting should touch only what you changed. If it rewrites a file you did
  not touch, stop and report it rather than shipping the churn.
- Paths in `.prettierignore` (fixtures, `example_kb/`, the changelog) are never
  formatted: their exact bytes are under test.

## 3. Code hygiene

- **No project scaffolding.** No work-item ids, wave or phase names, or spec
  section references in code, comments, test names or commit drafts. Comments
  describe what the code does, timelessly, to a reader who never heard of the
  plan. No history narration ("previously", "used to", "legacy").
- **No panics in production paths.** Propagate errors; tests may panic freely.
- **No dead code and no bare suppressions.** Unused code is wired up or not
  added. A deliberate lint suppression carries a reason and is the kind that
  reports itself when it goes stale.
- **No magic numbers, in production or in tests.** A limit, threshold, size,
  duration or retry count is a named constant with a comment, or a typed value
  the ecosystem provides. Test deadlines derive from the constants they test.
- **Imports at the top; no wildcard imports.**
- **Let the ecosystem do the work.** Before writing a parser, a mapping, a
  mirror struct, a hand-rolled retry or a copy of a helper, check whether the
  type system, the standard library or an existing dependency does it. A
  precedent in the tree is not a reason to copy its shape.
- **Stay in scope.** Fix exactly what you were asked to. Anything else goes in
  your report under "noticed, not fixed". Downstream doc updates are in scope
  only when your dispatch lists them.

## 4. STOP triggers are hard stops

Your dispatch lists STOP triggers. Hitting one means: stop, report what you
found, and wait. It does not mean route around it, or pick the interpretation
that lets you continue.

Always stop if the task as specified cannot work. You are expected to push back
with evidence when a specification is wrong: show the failing evidence, not an
argument.

## 4b. Resource limits

- **Memory-heavy work runs alone and guarded.** If the project has
  `.claude/hooks/memguard.sh`, builds and test suites go through it (the
  language guard hooks enforce this). Never two builds or suites in parallel;
  they contend for locks and memory.
- Benchmarks and stress tests start at small sizes; scale up only on request.

## 5. Verification gates

The exact commands live in `AGENTS.md` under `## Verification`. Run all of them,
from the repository root, in the order given. Universal rules:

- **Foreground, with a timeout, always.** Set the shell tool's timeout parameter
  on every build or test. Never run a command whose result you need in the
  background: you are a subagent, and once you return, a background command's
  completion does not wake you. If one call could exceed the ceiling, split it.
- **Capture exit codes properly.** Piping a build through `tail` or `grep`
  reports the pipe's status, so a failed build reads as success. Redirect to a
  file, check `$?`, then read the file.
- **"Zero tests ran" is a failure until explained.** A feature-gated target, a
  filter typo or a run from the wrong directory can report success with nothing
  executed. Check the count.
- **Never present a narrower command as the full gate.** A per-package fan-out
  is not a workspace check; a check that stops at the first failure is not a
  complete one.
- **Prove "pre-existing."** Show the failure lives in code you did not touch,
  and when that code last changed.
- If a gate genuinely cannot run, say so explicitly.

### Language and repository quirks

#### Rust

- **Gate commands:** `just rust-test`, `just rust-lint`, `just rust-fmt`,
  `just rust-check`, or all of them with `just rust-gate`. Never a bare
  `cargo fmt` (stable rustfmt ignores the options in `rustfmt.toml`) or a
  `cargo clippy` with other flags: the recipes carry the pinned nightly,
  `--features testing-mocks`, `-D warnings`, `--keep-going` and the job cap.
- **Without `--features testing-mocks`** clippy misses the mock-gated code.
- **The slow tests are opt-in.** Real-model tests are `#[ignore]` and download a
  model from Hugging Face; run `just e2e` only when your dispatch asks for it.
- **A change to a command's behaviour** is also run end to end against
  `example_kb/` (`just mdvs check example_kb`, for example). Report what you
  ran.
- **A partial run is not a workspace check.** Report which one you ran.

#### This repository

- Fixtures dodge bugs here in known ways: a single-format vault when the bug is
  in mixed YAML, TOML and JSON frontmatter; one file when the bug needs a type
  to widen across several.
- Downstream updates (`wiki/`, `book/`, `example_kb/`) are described in the
  `code-editing` skill.

## 6. A test must be able to fail

Every test you add as proof of a fix must be **shown red before the fix and
green after**, demonstrated, not argued:

1. Neutralise the fix in your working copy (delete the guard, restore the old
   ordering, invert the condition).
2. Run the test. Record the **actual values** from the failure.
3. Restore the fix. Run it again.
4. Put both observations in your report, with the real values.

If a fixture passes under the mutation, it does not exercise the bug: discard
it, build one that does, and say so. Fixtures dodge bugs in ways that look fine:
one step when the bug needs several, ASCII-only text when the bug is about bytes
versus characters, one item when the bug needs a collision, a short value when
the bug is about growth.

If you cannot build a discriminating fixture, say so plainly and why. **Do not
ship a test that passes either way.** Never fabricate a fault-injection seam; if
none exists, land the fix and report it as untestable, with the reason.

## 7. Reporting

Return, in this order:

- Confirmation you read this contract.
- Diff shape: each file and what changed in it.
- The red-then-green proof for each test, with real values.
- Gate output, honestly, including anything that did not run and why.
- Judgement calls, especially any deviation from your dispatch, with evidence.
- "Noticed, not fixed."

Do not commit. Do not stage. The coordinator commits, after the review.
