---
title: "<what happened, in one line>"
created: YYYY-MM-DD            # set by the pre-commit hook; may be earlier for an incident written up afterwards
updated: YYYY-MM-DD            # set by the pre-commit hook
severity: low                  # low | medium | high | critical
issue: 123                     # team projects: the forge issue, or delete
---

# <what happened, in one line>

Blameless. The subject is the system and the process, never a person.

## Summary

What broke, for whom, for how long, and how it was noticed.

## Timeline

| Time  | Event          |
| ----- | -------------- |
| hh:mm | first symptom  |
| hh:mm | detected (how) |
| hh:mm | mitigated      |
| hh:mm | resolved       |

## Root cause

The mechanism, down to the line of code or the missing check. "Human error" is
never a root cause: ask why the system allowed it.

## Why the tests did not catch it

Which tier should have, and why it did not (stub, missing tier, test that could
not fail, suite not run).

## What changes

Each action is a mechanical check where possible (a lint rule, a hook, a test, a
startup validation), and a work item otherwise. A lesson written only in prose
will be relearned.

| Action                             | Kind                 | Issue or work item |
| ---------------------------------- | -------------------- | ------------------ |
| Every network read races a timeout | structural lint rule | #123 or TODO-NNNN  |
