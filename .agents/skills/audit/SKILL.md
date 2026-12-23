---
name: audit
description: Multi-agent codebase audit across eight dimensions (correctness, state machines, concurrency, security, spec compliance, tests, performance, observability), merged, deduplicated and confidence-scored, then triaged with the human before anything is written. Use when the human asks to audit a component or the whole repository.
argument-hint: "[component path, or 'all']"
---

# audit

Target: `$ARGUMENTS`. If empty, ask which component to audit.

## 1. Scope

- Map the target to source paths (for example `crates/mdvs/src/index/`).
- Read previous audits in `wiki/assessments/audits/<component>/`: what was
  audited, when, which findings were fixed.
- Focus on **new and changed code** since the last audit
  (`git log --since=<last audit date> -- <paths>`). Re-audit unchanged code only
  to check for regressions.

## 2. Fan out

Launch **one read-only agent per dimension, in parallel, on the strongest
reasoning tier**. Never a search-only agent: search agents locate code, they do
not review it. Each agent receives the file list, the relevant spec pages and
the finding format below, and returns a structured list, not prose.

| Prefix | Dimension                     | Focus                                                                          |
| ------ | ----------------------------- | ------------------------------------------------------------------------------ |
| CORR   | Correctness                   | wrong results, off-by-one, swallowed errors, panics in production paths        |
| SM     | State machines                | invalid transitions, missing guards, skipped consequences, timer leaks         |
| CONC   | Concurrency and lifecycle     | tasks without handles, channel capacity, missing timeouts, deadlock potential  |
| SEC    | Security and input validation | auth gaps, token handling, unbounded input, denial-of-service vectors          |
| SPEC   | Spec compliance               | code against `wiki/spec/`; which side is wrong                                 |
| TEST   | Tests                         | untested error paths, tests that cannot fail, vacuous asserts                  |
| PERF   | Performance                   | hot-path allocations, unbounded growth, N+1 patterns                           |
| OBS    | Observability                 | missing correlation fields, misleading messages, silent failures, wrong levels |

Scale down for small targets: merge dimensions rather than skip them.

## 3. Merge

- Deduplicate: keep the most detailed copy, cross-reference the rest.
- Score confidence 0–100: 90+ verified in code; 70–89 very likely; 50–69
  plausible. **Drop anything below 50.**
- Verify every Critical finding yourself against the code.

## 4. Triage with the human (nothing is written before this)

Present one table, by severity:

```markdown
| ID | Severity | Confidence | File:Line | Summary |
| --- | --- | --- | --- | --- |
| CORR-C-1 | Critical | 95 | crates/mdvs/src/index/chunk.rs:142 | chunk offsets count bytes, not characters |
```

**Do not write any file yet.** The human confirms which findings are real,
decides priority and discusses fixes.

## 5. Record

Only after triage, write `wiki/assessments/audits/<component>/<YYYY-MM-DD>.md`:
scope, date, files, spec pages referenced, link to the previous audit, an
executive summary table (dimension × severity), then the findings. Confirmed
fixes become work items (`issue` skill); the audit record links to them.

## Finding format

```markdown
### CORR-C-1: <one-line title>

- [ ] Fix applied

**Severity:** Critical | Medium | Low
**Confidence:** 0–100
**File:** `path`, line N

**Problem:** what is wrong, quoting the code.
**Impact:** what goes wrong in production.
**Spec reference:** link, if any.
**Suggested fix:** concrete.
**Cross-references:** related finding ids.
```

IDs are `<PREFIX>-<C|W|I>-<n>`: Critical, Warning (medium), Info (low).
