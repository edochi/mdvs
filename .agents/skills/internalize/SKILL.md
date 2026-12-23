---
name: internalize
description: The "internalize" stage of a design→plan→implement→validate→internalize→save pipeline. Given a committed diff and read access to the code it touches, produce a self-contained, visual HTML explainer built for OWNERSHIP — understanding and being able to steer the change — NOT correctness checking (that's the validate & review stage). Real code snippets with relative paths, a file map, before/after views, SVG diagrams, a decision log in plain prose, and self-check exercises that reveal statically. No agent takes part once the page exists, nothing is scored, and nothing blocks the save. Adapted from Geoffrey Litt's /explain-diff.
---

# internalize

## Purpose

Agents write code faster than humans can absorb it, so _understanding_ — not
writing — is the bottleneck. The durable reason to understand isn't to
**verify** (that's the `validate` step) but to **participate**: you can't steer
the next iteration of a system you don't hold in your head, and you can't own
decisions you never saw made.

This skill is a **stateless transform**: given a diff and the code it touches,
it emits a visual HTML explainer that rebuilds understanding fast. It does _not_
decide how the diff was obtained, where the output lives, or when to run — those
are the caller's concerns (see Inputs / Output).

**It is a practice, not a gate.** The human may skip it at any time, nothing on
the page is scored or recorded, and nothing in it ever blocks the save.

**No agent after generation.** The agent's work ends when the page is written.
Every exercise on the page checks itself by a static reveal; no exercise sends
anything anywhere or asks a model to judge an answer.

## Inputs (contract)

The caller supplies:

- **A unified diff of a commit (or commit range)** and its **commit SHA**. The
  SHA anchors every snippet; an uncommitted working-tree diff is a fallback
  only, and then snippets are labelled `working tree` instead of a SHA.
- **Read access to the touched code** at that commit — enough of the tree to
  explore callers, callees, types and config, so the Background is real.
- **The worktree path** the wave lives in. All reading, and any run allowed
  below, happens there and nowhere else.
- _(optional)_ **Technical-depth hint** — `line` / `module` / `architecture`.
  Tunes how granularly the code is walked, never whether the objective is
  explained. If absent, infer it from diff size (see Guidelines).
- _(optional)_ **Run permission** — whether the agent may execute code at
  generation time for "predict, then reveal" (default: yes, under the rules in
  "Running code at generation time").
- _(optional)_ **Output target** — where to write the artifact. If absent, write
  to a scratch path and return it.

## Guidelines

**Grounding — this skill builds _ownership_, so it must never manufacture it.**
Every factual claim about the existing system and every asserted rationale must
trace to code you actually read, or to the diff, commits or comments. Tag each
non-obvious claim: **(stated)** — present in the diff, a comment or a commit
message; **(inferred)** — your read of the evidence, citing the file or symbol;
**(open question)** — not knowable from what you can see. Never present an
inference as a stated fact. An explainer that fabricates the "why" is worse than
none: the reader ends up owning a fiction.

**Real code, real paths.**

- Every code snippet is copied from the commit, never paraphrased, rewritten,
  shortened inside a line, or reformatted. Elisions are whole lines, shown as a
  `…` row that keeps the original line numbers on both sides of the gap.
- Every snippet has a header:
  `relative/path/from/repo/root.ext:START-END @ <short-sha>`. Lines are numbered
  with the file's real line numbers.
- Every mention of a file, function or type in prose names its path relative to
  the repository root (`crates/mdvs/src/render.rs`,
  `crates/mdvs/src/render.rs:42`), never an absolute path, never "the service
  file".
- Toy data in examples is labelled as toy data and never presented as code.

**Visual by default.**

- **File map** at the top: the changed files as a tree with `+added / −removed`
  line counts, each entry linking to where the walkthrough covers it. Generated,
  vendored and lockfile changes are listed, collapsed, and marked as not walked.
- **Before / after side by side** for every modified hunk that is walked: old on
  the left, new on the right, with the changed lines highlighted. New files show
  a single column; deleted code shows the removed lines with what replaces them.
  On narrow screens the two columns stack.
- **Diagrams only where the change alters a structure**, one family per kind of
  change: a flowchart for a control- or data-flow change, a state diagram for a
  state-machine change, a sequence diagram for a change in how components
  interact. No decorative diagrams; a change that alters no structure gets none.
- Diagrams are written in Mermaid and **rendered to SVG at generation time** (a
  containerised `mermaid-cli`, e.g.
  `docker run --rm -v "$PWD:/data" minlag/mermaid-cli -i diagram.mmd -o diagram.svg`),
  then inlined in the page. If rendering is unavailable, fall back to an
  HTML/CSS diagram; never ASCII art, never a Mermaid runtime in the page. Each
  diagram uses names that appear in the code, with their paths in the caption.

**Two independent axes — never conflate them.**

- **The wider objective (the "why") is always covered, and usually leads —
  independent of diff size.** Why this change exists, what larger goal it
  advances, what it unblocks next. A one-line flag flip can carry more strategic
  weight than a 500-line refactor; a small diff frees room to go wider.
- **Technical walkthrough depth scales inversely with diff size.** Count only
  human-authored lines (exclude generated, vendored and lockfile hunks):

  | Size (rough)             | Technical depth of the literate diff                                             |
  | ------------------------ | -------------------------------------------------------------------------------- |
  | ≲150 LOC, few files      | Walk essentially every hunk; concrete, line-level.                               |
  | ~150–800 LOC             | Function/module level; group by unit of behaviour.                               |
  | ≳800 LOC or multi-commit | _Sample_ the most consequential changes; name what you skipped; stay structural. |

  A caller-provided depth hint overrides the inferred bucket.

**Style:** clear, flowing, example-first prose. Concrete over abstract; every
concept gets toy data; smooth transitions. Callouts for key concepts,
definitions and important edge cases.

**Running code at generation time** (for "predict, then reveal"):

- Only inside the wave's worktree, and only commands that do not modify tracked
  files: an existing test (`pytest tests/test_x.py::test_y`,
  `cargo test -p orders some_test`), or a scratch example written **outside the
  worktree** (the agent's scratch directory) that imports or calls the code.
- Under the project's guard rules (timeout, memory guard, foreground).
- The exact command, the commit and the captured output are shown with the
  reveal. If nothing can be run, the exercise is omitted. **Never invent or
  "expect" an output.**

**Degenerate & mixed diffs — resolve these before applying the template:**

- **Empty diff** → say so and return; produce nothing.
- **Formatting / whitespace-only** → collapse the walkthrough to one line ("no
  behavioural change") and spend the budget on _why_ the reformat happened. No
  exercises.
- **Generated files / lockfiles / vendored code** → "N generated files changed
  as a consequence of X; not walked." Never line-walk them.
- **Pure deletions** → the objective _is_ the story: why remove this, what
  depended on it, what replaces it.
- **Renames / moves** → structural; show old path → new path, not delete plus
  add.
- **Touched code you cannot read** → mark it as "couldn't read X; treated as a
  black box" — never invent it.

## Template

The page has these sections, in order. No standalone "read this first" preamble.

0. **File map** — as above.
1. **Background** — the existing system the change touches: a _collapsible_ deep
   background for someone new to the area, then a narrow background directly
   relevant to the change, with real snippets of the code it builds on.
2. **Intuition** — open with the **wider objective**, then the essence of the
   mechanism with toy data and, if the change alters a structure, its diagram.
3. **Literate diff** — the changes in a _conceptual_ order (never files
   alphabetically), grouped by idea, each walked hunk as a before/after view
   with prose around it. At `architecture` depth, walk representative changes
   and name what was sampled out.
4. **Decision log** — plain prose, the ownership section. Find the real forks: a
   non-obvious data structure or algorithm, an error-handling strategy, the
   shape of a boundary, a compatibility accommodation, a name that encodes a
   concept, something added defensively, something conspicuously _not_ done.
   **2–4 genuine decisions**, most consequential first; if there is none, say
   so. For each: the decision, the options considered, what was chosen, why
   (tagged stated / inferred / open), and what was given up.
5. **Check yourself** — 2–4 exercises picked by the kind of change, about 5–10
   minutes in all. All reveal statically; none is scored.

   | Exercise                       | When                                                   | How it works                                                                                                                                                                     |
   | ------------------------------ | ------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
   | **Teach-back**                 | always (except no-behaviour diffs)                     | A text box: "In 3–5 sentences: what changed, and why?" Reveal shows the explainer's 3–5 key points, each with a checkbox for the reader to tick what their summary covered.      |
   | **Decision replay**            | the diff has a real design fork                        | For one or two decisions from the log, only the options are shown; the reader picks, then reveals what was chosen, why, and what was given up.                                   |
   | **Predict, then reveal**       | behaviour changes, and something could be run          | A concrete input or scenario (toy data), a text box for the prediction, then the real captured output with its command and commit.                                               |
   | **Where would you change it?** | refactors, new modules, new boundaries                 | "To add Y, which file or function would you touch?" The reader clicks an entry in the file map (or a listed symbol), then reveals the answer as `path:line` with a one-line why. |
   | Multiple choice                | optional, only when it adds something the others don't | At most 5 questions, comparable option lengths, distractors that are plausible misconceptions, options shuffled at render; per-option feedback on reveal; no score shown.        |

   Rules for every exercise: the answer is hidden until the reader asks for it;
   free text stays in the page and is never sent, stored or graded; no score, no
   pass/fail, no closing exhortation.

## Output (contract)

- **One self-contained HTML file**: CSS, JS and SVG inline, no external
  requests, no Mermaid or other runtime libraries. One long page with a header
  (commit, branch, date) and a table of contents; responsive (side-by-side views
  stack on narrow screens); readable in light and dark.
- **Stores nothing**: no `localStorage`, `sessionStorage`, cookies, IndexedDB or
  network calls. Reloading the page resets it.
- Write it to the caller's output target if given, else a scratch path.
- If the caller specifies `<head>` metadata, emit it exactly as given.
- **Return the artifact path** and stop.

**Required post-render checks** (fix and re-render on any failure):

1. Every snippet header's path exists at the commit
   (`git cat-file -e <sha>:<path>`) and the snippet's lines match the file at
   that commit, line for line.
2. Every path in the page is relative (no absolute paths, no `~`).
3. Every code block preserves whitespace (`<pre>` or
   `white-space: pre`/`pre-wrap`).
4. The page contains no storage API, no `fetch`/`XMLHttpRequest`/`WebSocket`,
   and no external `src`/`href`.
5. Every "predict, then reveal" output was captured by a command recorded in the
   page; none was written by hand.
6. If the optional multiple-choice block is present, every multi-select question
   has its own check button and the reveal logic tolerates a missing one.

## Notes

- Adapted from Geoffrey Litt's `/explain-diff` (HTML variant, "Understanding is
  the new bottleneck"). The deltas: real snippets anchored to a commit, a file
  map, before/after views, SVG diagrams, a decision log, self-check exercises in
  place of a gating quiz, and no agent or scoring after generation.
- Why these exercises: explaining in one's own words helps comprehension more
  than recognising an answer, and predicting behaviour before seeing it exposes
  a wrong mental model. Multiple choice is kept only as an optional extra.
- The explainer is a lens, not a replacement for the code; the reader still
  reads the raw diff afterwards. A working principle, not page text.

## Keeping the practice alive

Explainers are the first practice to fade under time pressure. Decide up front,
per project, which waves always get one (new modules, anything touching an
invariant, anything the human could not have written), keep the default small
(file map, decision log, one teach-back), and record a skipped explainer as a
conscious choice in the wave's notes rather than a silent one.
