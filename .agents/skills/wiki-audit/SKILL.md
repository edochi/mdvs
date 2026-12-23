---
name: wiki-audit
description: Keeps the project wiki true to the code. Lists the wiki pages whose covered code changed since they were last compared with it (and the book chapters whose sources changed), has each one checked claim by claim against the current code, corrects the pages, and moves verified_at to the commit read. Use inside the `wave` skill before the save, when asked to audit the wiki, before a release, or when the wiki is suspected to be out of date.
---

# wiki-audit

Scripts cannot judge whether a page still describes the code; they can only say
where to look. So the work is split: a script picks the pages, an agent checks
them.

## What verified_at certifies

`verified_at: H` on a page means "at commit H, this page and the code agree".
Record the commit whose code you **read**, not the commit that fixes the page:
you read the code at H and commit the corrections as H+1, which changes only the
wiki, so the code at H+1 is the code at H.

## Why one cumulative diff is enough

`git diff X..Z` compares two snapshots, the tree at X and the tree at Z, not the
sum of the commits between them: a line added and later removed does not appear;
a function rewritten three times appears once, as it is now. The page must
describe the code at Z. At X the page and the code agreed, so every claim about
code that did not change since X still holds; only claims the diff touches need
reading again. Page edits made after X without an audit are re-read too.

## Procedure

1. **Select** (no LLM): run `just wiki-stale` (every page whose covered code
   changed since its `verified_at`, pages never audited, chapters whose sources
   changed) or `just wiki-stale <base>` inside a wave (the pages covering the
   wave's diff, and the changed files **no page covers**).
2. **Check** each selected page, in the `wiki-auditor` agent (one per few pages;
   read-only on the code):
   - read the page, `git diff <verified_at> -- <covers>` (or the wave's diff),
     and the current code;
   - for every claim the diff touches: **holds** (cite `file:line`),
     **outdated** (cite the code that contradicts it, and the correction), or
     **missing** (something new the page should say);
   - for a chapter: the same, against the bodies of its sources.
3. **Fix**: apply small corrections directly; propose large ones to the human,
   and move the page to `review` until they are made. Set `verified_at` to the
   commit read (quoted). For a chapter, set it in `book/sources.toml`.
4. **Uncovered files**: list them for the human. Each is a missing page, or a
   `covers` that is too narrow.
5. **Record**: one line in today's log under **Done**: pages audited, pages
   changed, the commit read.

## Rules

- **No rubber stamp.** `verified_at` moves only with a citation for every claim
  the diff touches. The citations go in the report to the coordinator.
- **The code wins** unless the page records a decision the code has not caught
  up with; then say so, and ask.
- **Pages with `covers: []`** (for example a standard) are re-checked when the
  system's shape changes, not by this selection.
- **Scope**: only the pages selected. An audit that rewrites the wiki is a
  different task.
