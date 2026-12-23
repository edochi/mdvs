---
name: readiness
description: Walks the user through every aspect a project must consider before production (data, identity, security, protocols, delivery, observability, testing, licences and more), tracks each aspect's level in wiki/readiness/, proposes solutions with their reasons and sources, and gives an honest verdict on whether the project is ready. Use at project kickoff, when reviewing one aspect, when a change touches an aspect nobody has examined, or when the user asks how far the project is from production.
---

# readiness

A design discussion covers what the people in it think of. The aspects nobody
thinks of (restoring a backup, revoking a token, renewing a certificate, the
licence of a transitive dependency) are the ones that surface in production.
This skill walks a fixed catalogue so that none is forgotten.

- The catalogue: `references/catalogue.md` (14 areas, each aspect with its
  questions and what `verified` means).
- The decision guides and the recommendation format: `references/guides.md`.
- The page template: `templates/aspect.md`.

## Levels

| Level            | Meaning                              | Evidence on the page                                                        |
| ---------------- | ------------------------------------ | --------------------------------------------------------------------------- |
| `unexamined`     | nobody has considered it yet         | none                                                                        |
| `not-applicable` | considered and deliberately excluded | a `## Why not applicable` section and an `owner`                            |
| `decided`        | the design is written                | links to the `spec/` pages and the log entries of the decision              |
| `implemented`    | the code exists                      | links to the code or the closed work items                                  |
| `verified`       | a check proves it                    | the tests or gate checks named                                              |
| `operable`       | it can be run in production          | alerts, a runbook, a rehearsal done (a restore, a rollback, a key rotation) |

Raise a level only with its evidence on the page. Excluding an aspect on purpose
is fine; forgetting it is not, so `unexamined` is the one level that always
shows up in a verdict.

## Modes

### kickoff

1. Create one page per aspect from the catalogue, at `level: unexamined`, from
   the template. Set `critical: true` for the areas marked critical.
2. Ask which optional modules apply (payments, file uploads, search, machine
   learning, anything domain-specific) and add their aspects.
3. Walk the areas **one at a time** with the user. For each aspect: relevant, or
   `not-applicable` with the reason written on the page. Do not try to design
   everything now; the goal is that every aspect has been looked at.
4. Write the session's decisions to today's log.

### review <aspect>

1. Read the aspect's page, its questions in the catalogue, the spec pages it
   links, the recent log, and the code it concerns.
2. For each open question, propose an answer in the recommendation format
   (`references/guides.md`): proposal, why, based on, assumptions, tools. Use
   the decision guides where one applies.
3. When the user decides: write the design on the cross-cutting spec page (the
   catalogue says which folder), link it from the aspect page, add the decision
   to today's log (and an assessment if it is large, see the `spec` skill), and
   open work items for the gaps.
4. Raise the level only as far as the evidence goes.

### status

Run `just readiness` (a report; it never fails), then give the verdict:

- **ready**: every aspect at least `verified` or `not-applicable`, critical ones
  `operable`;
- **ready with risks**: list each gap, what it could cost in production, and
  what would close it;
- **not ready**: name the gaps serious enough to wait for, and why.

Say plainly where the project stands and what you think. The decision to release
is the user's. If the user releases with known gaps, write them on each aspect
page under `## Accepted risks` (who accepted, when, why) and in today's log;
`just readiness` lists them until they are closed.

### During a wave (the `wave` skill)

At design time, list the aspects the change touches. If one is `unexamined`, say
so and offer to review it before the wave; the user chooses.

## Recommending tools

Open-source tools by default. Mention a commercial tool as "would need a
licence". Never assume access to an external service.
