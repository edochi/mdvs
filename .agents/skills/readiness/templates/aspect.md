---
status: draft
created: YYYY-MM-DD            # set by the pre-commit hook
updated: YYYY-MM-DD            # set by the pre-commit hook on every change
level: unexamined              # unexamined | not-applicable | decided | implemented | verified | operable
critical: false                # true for data, identity, security, delivery by default
# owner: forge-handle          # required for not-applicable; team projects always
---

# <Area>: <aspect>

## Questions

- <each question from the catalogue, with its answer as a link to the spec page
  or log entry that holds it, or "open">

## Evidence

- <what proves the current level: spec pages, code, tests, alerts, rehearsals>

## Gaps

- <what is missing for the next level, with the work item or issue>

<!-- For level not-applicable, add:
## Why not applicable

<the reason, and what would make it applicable again>
-->

<!-- When the user releases with this aspect below its expected level, add:
## Accepted risks

- <the gap>, accepted by <who> on <date>: <why>. Log: <link>
-->
