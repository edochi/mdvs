---
name: log
description: The daily decision log in wiki/log/. Write each decision the human makes, with its reasons and the human's own words, to today's log in the same turn it is made; also open questions and what was done. Use whenever a decision is taken in conversation, when a Stop or PreCompact hook reports a missing log entry, at the end of a wave, or when asked why something was decided.
---

# log

Most design decisions are made in a conversation with an agent, and the
conversation is gone when the session ends or is summarized. The log keeps the
main points, never the transcript. The spec says what the system is; the log
says why it became that.

## File

| Project            | File                                                                      |
| ------------------ | ------------------------------------------------------------------------- |
| one developer      | `wiki/log/YYYY-MM-DD.md`                                                  |
| several developers | `wiki/log/YYYY-MM-DD-<handle>.md`, so two people never edit the same file |

Create it from `templates/daily-log.md` on the first decision of the day.
`created` must equal the date in the file name; the hook sets `updated`.

## When to write

- **In the same turn the human decides**, not at the end of the session.
- When the `Stop` hook sends you back: write what was decided, or say in one
  line why the change decided nothing (a typo fix).
- Before a manual compaction, and after one (the `SessionStart` hook shows you
  today's log: add whatever the summary has that the log does not).
- At the end of a wave: one line under **Done**.

## What to write

Each decision is an H3 under `## Decisions`, so it has an anchor that
assessments and readiness pages can link:

```markdown
### Use gRPC between the desktop client and the API

- **Decided:** gRPC with protobuf; the public API stays HTTP and JSON.
- **Why:** we own both ends; one schema generates both; a breaking-change check in the gate.
- **Based on:** the user, in session: "the desktop client is ours"; [protocols](../readiness/protocols-choice.md).
- **Rejected:** HTTP and JSON everywhere (no generated client, no compatibility check).
- **Changed:** [architecture](../spec/architecture.md).
```

- Quote the human's words when they set a constraint; say who said it.
- A **large** decision (hard to reverse, several options compared, evidence
  needed, a critical readiness aspect, someone else must agree) also gets an
  assessment; the log entry links it. See the `spec` skill.
- Leave out transcripts, tool output, and anything obvious from the diff.

## Today's log is a working document

During the day, edit today's file as the conversation moves, rather than only
appending:

- refine an entry when its reasons become clearer, or merge two entries that
  turn out to be one decision;
- when a decision changes the same day, rewrite its entry to the final decision,
  and keep the abandoned option under **Rejected** with the reason;
- keep **Done** and the open questions current, removing a question once it is
  answered (the answer is a decision).

The log should read as the day's outcome, not as a transcript of how it got
there. Keep heading text stable once other pages link it.

## Earlier days

A log is normally not edited after its day. A decision that changes is a new
entry today, linking back to the old one. Fixing a typo or a broken link, or
adding something forgotten, is fine: pre-commit warns so it is a choice, and
`updated` records when. Never rename a decision heading: its anchor is linked.

## Answering "why"

To answer why something is the way it is: search the log first
(`mdvs search "<topic>" wiki`, or grep `wiki/log/`), then the assessments it
links.
