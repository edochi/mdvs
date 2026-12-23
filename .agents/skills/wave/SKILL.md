---
name: wave
description: Orchestrates one unit of change (a "wave") through a design→plan→implement→validate→save cycle that keeps the human in the decision seat. Each wave runs on its own branch in its own worktree (`.worktrees/<slug>`, ignored by git). One implementor writes at a time; adversarial reviewers attack the result; the coordinator verifies everything; the wiki is re-checked against the change before save. Use when driving a non-trivial change end-to-end with an agent doing the writing.
---

# wave

## Why this exists

Agents write code faster than a human can absorb it. The bottleneck is no longer
writing, or even verifying (agents increasingly self-verify), but **ownership**:
you cannot steer the next iteration of a system you do not hold in your head,
and you cannot feel responsible for decisions you never saw made.

Left alone, the loop collapses to "agent writes → coordinator validates → human
rubber-stamps a commit they never read". `wave` prevents that by routing every
change through gates the human owns.

`wave` is the orchestrator. It does not explain diffs, review or implement. It
sequences those stages and enforces their gates.

## The pipeline

| Stage                         | What happens                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            | Gate owner                                            |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------- |
| 1. **Design**                 | Settle every real decision (a fork) with the human, in rounds: see _The design rounds_. **Always run the `designer` agent before asking about the solution**: it grounds the options in real code, decides with the language conventions where each new piece goes, judges whether the package's structure still holds after the change (a restructuring it needs is a fork of its own, before the feature), hunts for the flaw that sinks the design, and, where the project has `wiki/readiness/`, lists the readiness aspects the wave touches. An aspect still `unexamined` is said out loud, with an offer to review it first; the human chooses. The coordinator then **verifies every load-bearing claim** against the code before passing it on. Agents never decide a fork. Each decision goes to today's log as it is made (the `log` skill). | **Human** decides each fork.                          |
| 2. **Plan**                   | Draft the implementor's prompt: decisions baked in, STOP triggers enumerated, anti-patterns forbidden, downstream updates listed (wiki pages, `book/`, `example_kb/`; see the `code-editing` skill). The wiki pages come from searching `wiki/` for the files the wave will touch and the components they belong to (with `just wiki-stale <base>` where the project has it), plus any cross-cutting page whose policy changes. Show the scope for anything non-trivial. Once the scope is agreed, create the wave's branch and worktree (`scripts/wave-worktree.sh new <slug>`: `.worktrees/<slug>` on branch `wave/<slug>`, never inside another wave's worktree); every later stage runs in it.                                                                                                                                                      | Coordinator drafts; human sees scope.                 |
| 3. **Implement**              | **One** `implementor` (or `implementor-light` when the design is a checklist) writes the change, updates the wiki pages listed in the plan, and runs the full gate itself before returning. Never parallel implementors.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                | Coordinator.                                          |
| 4. **Validate and review**    | The coordinator verifies the output against the code and re-runs the gate, classifying any failure as pre-existing (proved on the baseline) or real. Then `reviewer` agents attack the change, **one lens each**, scaled to the size of the change: the **scope** lens on every wave (does it do what was asked, all of it and nothing else; the dispatch names the work item and the log entries with the decisions of stage 1); the **conventions** lens on every wave that changes code (the language's rules and examples, one by one); correctness for any behaviour change; layering/API and test quality for coupled work; the **simplicity/idiom** lens on every new module or any diff over a few hundred lines; the **structure** lens, over the whole package, on every wave that adds a module or a package.                                | Coordinator routes and verifies.                      |
| 5. **Wiki check**             | `just wiki-stale <base>` lists the pages covering the wave's diff, the chapters whose sources it changed, and the changed files no page covers. Check each page against the code, cite the code for every claim the diff touches, fix the page and move its `verified_at` (the `wiki-audit` skill, with its `wiki-auditor` agent, where the project has it). Uncovered files go to the human: a missing page, or a `covers` too narrow.                                                                                                                                                                                                                                                                                                                                                                                                                 | Coordinator verifies; human rules on uncovered files. |
| 6. **Internalize** (optional) | Commit locally in the wave's worktree so the explainer anchors to a stable commit, then dispatch `internalizer` on that commit, in that worktree. The human reads the explainer and does as many of its self-check exercises as they want. No agent takes part after the page is generated; nothing is scored or recorded; nothing here blocks the save. The human may skip it for any wave.                                                                                                                                                                                                                                                                                                                                                                                                                                                            | **Human** engages, or skips.                          |
| **Save** (last)               | Check today's log has the wave's decisions and a line under **Done**; write them if not. Commit, push, and open or update the pull request (merge request on GitLab). The human reviews it there, and merges it or asks for the merge; the next wave starts on their word. After the merge, remove the wave's worktree and local branch (`scripts/wave-worktree.sh done <slug>`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | **Human** reviews and authorizes the merge.           |

What makes this different from "just use an agent": the **design gate** (the
human decides the forks) and the **save gate** (nothing is merged without the
human's word). The internalize stage, where the project has it, adds a third:
the human builds real understanding of the diff before it ships, at their own
pace.

## The design rounds (stage 1)

The forks are put to the human as an interview, not as one long list. The method
is the one of a `grilling` skill; use it where one is installed. In short:

1. **Read what is settled**: the wiki and the last days of the log. Ask only
   what is still open, and never ask for a fact the code can answer.
2. **If what the change is for is unclear, ask that first**, before the
   `designer` runs: its forks assume the problem is the right one.
3. **Each round asks every fork that can be decided now**, numbered, each with a
   recommended answer and its reason, worded so that "yes" accepts it. A fork
   that depends on another open one waits for a later round. Then stop and wait.
4. **After each round, write the answers to today's log** and work out the next
   round from them. An answer that changes the design goes back to the
   `designer`. The wiki pages change in stage 3, with the code.
5. **Done** when no fork is open and the human confirms it. Only then plan.

A round with several forks, or options worth comparing side by side, can go on a
page in the human's browser with a `decision-pages` skill, where one is
installed; the answers come back to the agent by themselves.

## The wave team (stages 3–4)

Stages 3 and 4 run as a small, persistent team. Agents keep their context after
they return and are resumed by id, so the team iterates without re-explaining
itself.

1. Spawn the implementor. When it returns, spawn the reviewer(s). Keep every
   agent id.
2. Reviewers return findings. The coordinator **triages before anything reaches
   the implementor**: verify each finding against the code (hardest on critical
   or behaviour-changing ones, since adversarial reviewers over-report), and
   drop the over-harsh, the stylistic nitpick and the unnecessary. Pass on only
   real findings, rephrased as concrete asks.
3. Resume the **same implementor** with the verified fixes.
4. Resume the **same reviewers** to check each finding was addressed.
5. Loop until clean. A new wave starts a fresh team.

Bounds:

- **Hard cap: two fix → re-review rounds.** Still blocked after the second? Stop
  and bring the open issues to the human. If reviews keep exploding, the wave
  was too big: split it.
- **Protect uncommitted work.** Reviewers never touch the shared tree, not even
  a probe file they promise to revert: the revert takes the implementor's
  uncommitted changes in that file with it. A reviewer that must execute code
  gets an isolated worktree.
- **Filter, do not forward raw.** The implementor sees a curated set of verified
  issues, never the adversarial dump.

## The roster

Agents live in `.claude/agents/` and pin their own model tier and effort.

- `designer`: grounds the design in the code, and says which fork depends on
  which (stage 1).
- `implementor`; `implementor-light` for waves whose design lists every site,
  test and fixture.
- `reviewer`: read-only, one lens per dispatch: scope, correctness,
  layering/API, test quality, simplicity/idiom, conventions, or structure (the
  whole package, not the diff).

And, where the project has them:

- `designer-deep`: a second opinion, or a cross-codebase feasibility study.
- `wiki-auditor`: compares wiki pages with the code (stage 5).
- `internalizer`: the explainer (stage 6).

Override effort per dispatch only when a wave needs it, and say why in the
prompt.

## The contract lives in a skill, the conventions in `docs/`

Implementors and reviewers preload `agent-contract`. That skill is the single
source of the rules the agent must follow: tree safety, hygiene, the real gate
invocations, red-then-green proof. Every agent of the pipeline also reads the
language conventions and their examples, at the paths `AGENTS.md` gives under
_Conventions (rust)_. **Do not restate either in dispatch prompts**: a
hand-copied rule drifts, and a dropped line costs real work. The prompt carries
the task; the skill and the conventions carry the rules.

## Coordinator rules

- **Surface decisions, do not make them.** A fork the human has not ruled on
  stops the wave.
- **Agent output is a hypothesis.** Read the real file before acting on any
  claim.
- **One implementor at a time; reviewers may be several**, in separate contexts
  so review stays adversarial.
- **Prove "pre-existing"** on the untouched baseline.
- **One wave, one branch, one worktree.** The wave's worktree is created at
  stage 2 and removed after the merge; never edit the default branch, the main
  checkout, or another wave's worktree. Agents work inside the wave's worktree
  and never run `git worktree` themselves.
- **Commit discipline.** Commit and push on the wave's branch without asking:
  stage files by name, only the wave's, and say in the conversation what was
  committed. Never push to the default branch. Nothing is merged unless the
  human asks for that merge.
- **No project scaffolding in new code**: grep the diff for work-item ids and
  wave names before proposing the commit.

## Closing a work item: the range gate

A work item is not `done` because its waves passed review. Each reviewer saw a
diff through one lens; nobody saw the composed system. **The range gate is
required**: no work item moves to `in review` or `done` without it, and the
coordinator does not offer to skip it. Before moving the item:

1. **Whole-range review.** One read-only reviewer over the item's full commit
   range: correctness of the composed system across every actor and lifecycle
   state; completeness against scope; a **predicate audit** (every site that
   answers the same question answers it the same way); test discrimination for
   every guard; record vs code (wiki, book, fixtures). Its findings become waves
   or deferrals, never footnotes.
2. **Structure and conventions over the whole package.** Two more reviewers, on
   the package as it now stands rather than the range: the structure lens and
   the conventions lens. Diffs that each looked fine can add up to a package
   nobody can find their way in.
3. **Resolution checked claim by claim.** Every sentence in the Resolution that
   says what the code does is verified against the code before it is written.
4. **Every deferral has a home** that actually contains it: grep the target item
   for it.

A lesson applied only at the site where it bit is not applied. Grep every site.

**Long work items.** When a work item runs to more waves, run the structure lens
over the whole package every third wave as well, without waiting for the range
gate: a structural problem found after five waves costs a restructuring of all
five.

## Internalize explainers

Explainers live in `docs/internalize/<slug>.html`: one self-contained HTML file
per wave, tracked, and committed with the wave it explains. This repository is
public, so they are published with it. The commit, the base and the date go in
the `<head>` as `<meta>` tags, so the record stays greppable.

## Scope

Use `wave` for a unit of change, not an epic: one cycle per wave, the human in
the loop between waves. For trivial mechanical edits it is overkill.
