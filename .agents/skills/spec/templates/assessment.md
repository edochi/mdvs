---
title: "<the question, as a noun phrase>"
created: YYYY-MM-DD            # set by the pre-commit hook; may be earlier for a decision written up afterwards
updated: YYYY-MM-DD            # set by the pre-commit hook
commit: "abc1234"              # the commit the claims were checked against; quoted
based_on:                      # what the decision rests on: log entries (with anchors) and pages
  - ../log/YYYY-MM-DD.md#<decision-heading>
# superseded_by: YYYY-MM-DD-later-record.md   # added when a later change invalidates the premise
# issue: 123                   # team projects
---

# <title>

## Question

As of YYYY-MM-DD, <what was asked>.

## Options

| Option | For | Against |
| ------ | --- | ------- |

## Measured

The numbers, and how they were measured. Never claim a win that was not
measured.

## Decision

What was decided, and why.

## Carried into

The living pages that now state the decision, each with what it gained. An
assessment whose decision is not carried into `spec/` is not finished.

- [<page>](../spec/<area>/<page>.md): <what it now states>
