# Wiki guide

How the project wiki (`wiki/`) is organised: what each folder holds, its fields
and its rules. Paths are relative to `wiki/`.

**A folder is created with its first page.** The layout below says where a page
goes when there is one to write, not what a project must have.

The wiki is the project's source of truth for design, written for the agents
working on it and readable by people. It is plain Markdown, opens as an Obsidian
vault, is validated on every commit (`just docs-check`: the
[mdvs](https://github.com/edochi/mdvs) schema, `scripts/docs-meta.py`, and
`lychee` for links), and is searchable by meaning with
`just docs-search "<query>"`.

`wiki/README.md` is the only page without frontmatter.

## Two kinds of page

| Kind            | What it is                             | Changes after writing?                                           | Folders                |
| --------------- | -------------------------------------- | ---------------------------------------------------------------- | ---------------------- |
| **Living page** | Describes the system as it is now      | Yes, whenever the system changes                                 | `spec/`                |
| **Record**      | Describes something at a point in time | Normally no. A later change adds `superseded_by` or a new record | `log/`, `assessments/` |

A living page is wrong as soon as the code moves on; a record is right forever
about the moment it describes. Every folder a project adds later is one kind or
the other.

## Layout

The folder is the page's type, so there is no `type` field; `mdvs.toml` gives
each folder its fields.

| Path                                                                                                                              | What lives there                                                                                                              |
| --------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| `spec/terminology.md`                                                                                                             | every term and type name, defined once                                                                                        |
| `spec/architecture.md`                                                                                                            | the component map                                                                                                             |
| `spec/commands/<name>.md`                                                                                                         | one page per CLI command: its pipeline, flags, output and errors                                                              |
| `spec/domain/`                                                                                                                    | scope, non-functional requirements                                                                                            |
| `spec/components/<name>.md`                                                                                                       | **vertical**: one page per component, named like the package: its state, messages, configuration, constants                   |
| `spec/workflows/<name>.md`                                                                                                        | sequences across components                                                                                                   |
| `spec/protocols/`, `data/`, `identity/`, `security/`, `infrastructure/`, `delivery/`, `observability/`, `operations/`, `testing/` | **cross-cutting**: how the whole system handles one concern, one folder per area                                              |
| `log/`                                                                                                                            | the daily decision log (the `log` skill)                                                                                      |
| `assessments/`                                                                                                                    | decisions that weighed several options, and findings, dated; history, not the blueprint: each outcome is carried into `spec/` |

**One fact, one place.** A policy (token lifetime, the retry rule, the backup
schedule) lives on its cross-cutting page; the component that implements it
links there and does not restate it.

File names are lowercase kebab-case. Templates for new pages are in the skills:
`spec` for living pages and assessments, `log` for the daily log.

## Fields

Every page except `wiki/README.md` carries `created` and `updated`, set by the
pre-commit hook and checked against git. Living pages add:

| Field           | Type               | Required                                        | Meaning                                                                                                                                      |
| --------------- | ------------------ | ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| `status`        | enum               | always                                          | see [status](#status)                                                                                                                        |
| `covers`        | list of globs      | on `spec/` pages                                | the code the page describes, relative to the repository root, e.g. `["crates/mdvs/src/index/**"]`; `[]` when it describes no particular code |
| `verified_at`   | commit SHA, quoted | when `validated`                                | the commit whose code the page was compared with (see [keeping the wiki true](#keeping-the-wiki-true))                                       |
| `superseded_by` | relative link      | when `superseded`                               | the page that replaces this one                                                                                                              |
| `owner`         | string             | team projects (make it required in `mdvs.toml`) | the forge handle of the person who answers questions about the page                                                                          |
| `issue`         | integer            | optional                                        | the forge issue the page belongs to                                                                                                          |
| `tags`          | list               | optional                                        | values from the fixed list in `mdvs.toml` only                                                                                               |

Records add `title` (except logs), `superseded_by` when a later change
invalidates the premise, and, on assessments, `commit` (what was examined,
quoted) and `based_on`: the log entries and pages the decision rests on. The
folders a project adds bring their own fields, listed in `mdvs.toml`. Quote
every SHA: YAML reads an all-digit SHA such as `5345077` as a number.

### Status

```mermaid
stateDiagram-v2
    [*] --> draft
    draft --> review: complete
    review --> validated: checked against the code at verified_at
    validated --> review: an audit found it outdated, fix too large to apply at once
    review --> draft: substantial rework
    validated --> deprecated: the thing it describes is being removed
    deprecated --> superseded: replacement page exists
    validated --> superseded: replacement page exists
    superseded --> [*]
```

| Status       | Meaning                                                                   | Who may rely on it           |
| ------------ | ------------------------------------------------------------------------- | ---------------------------- |
| `draft`      | being written; may be wrong                                               | nobody                       |
| `review`     | complete, not yet checked against the code, or found outdated by an audit | readers, with care           |
| `validated`  | checked against the code at `verified_at`                                 | everyone, agents included    |
| `deprecated` | still true, but the thing it describes is going away                      | readers maintaining old code |
| `superseded` | replaced by `superseded_by`; the body is no longer maintained             | nobody; follow the link      |

## Dates

| Field     | Rule                                                                                                                                                                             |
| --------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `created` | living pages: the author date of the commit that added the file. Records: not later than that date (a record may describe an earlier day, for example one written up afterwards) |
| `updated` | the author date of the last commit that changed the file                                                                                                                         |

The hook sets both; `docs-meta check` compares them with git, so CI needs the
full history (`fetch-depth: 0`). When the hook stamps a file, the commit stops
once: stage the stamped file and commit again. A project that squashes merges
runs the check with `--tolerance-days N`.

## Keeping the wiki true

`verified_at` on a page is the commit whose code the page was compared with. To
re-check a page, read the cumulative diff `git diff <verified_at>..HEAD` on the
page's `covers`, plus the current code and page. A cumulative diff compares two
snapshots, so changes that cancel out between the two commits do not appear, and
the reader sees the code as it is now, which is what the page must describe.

1. `just wiki-stale` (`docs-meta stale`, no LLM) lists the pages whose covered
   code changed since their `verified_at`, the pages never checked, and, with a
   base revision, the changed files that no page covers.
2. Check only those pages, cite the code for every claim the diff touches,
   correct the page, and set `verified_at` to the commit read (not the commit
   that fixes the page).

It runs inside `wave` on the wave's diff, on request, and before a release.

## The daily log

One file per day, `log/YYYY-MM-DD.md` (with several developers,
`log/YYYY-MM-DD-<handle>.md`, so two people never edit the same file). The agent
writes a decision there **in the same turn** the human makes it: what was
decided, why, what it is based on (links, or the human's words quoted), what was
rejected, what changed. Open questions and what was done go there too. Never
transcripts.

- A turn that changed living pages ends with today's log changed too: a `Stop`
  hook checks it (`scripts/hooks/`), and pre-commit warns.
- A log is normally not edited after its day; a decision that changes is a new
  entry today linking back. Fixing a typo or adding something forgotten is fine;
  pre-commit warns so it is a choice.
- A decision is **large**, and gets an assessment linked from the log, when it
  is hard to reverse, compared several real options, needed evidence, touches a
  critical aspect (data, identity, security, delivery), or needs someone outside
  the conversation to agree. Otherwise the log entry is enough.
- An assessment is never the source of current state. Its decision is written in
  full into the living pages it changes, which may link it as history; the
  assessment lists them under **Carried into**.

## Links

Standard Markdown links with relative paths:
`[Terminology](spec/terminology.md)`,
`[Order ID](spec/terminology.md#identifiers)`. No `[[wikilinks]]`.
`docs-meta check` rejects them outside code, and
`lychee --offline --include-fragments` checks every local link and anchor. In
Obsidian, turn off `Settings → Files and links → Use [[Wikilinks]]` and set
`New link format` to `Relative path to file`.

## Records

For readers, agents included:

1. If a record and the code disagree, the code is right.
2. A record's claims hold as of its `created` date, against its `commit`.
3. A `superseded_by:` means its premise expired. **Its absence means nothing**:
   nobody revisits every old record.

For writers:

1. Write "as of <date>, the system does X", never "currently".
2. Put measured numbers in, with how they were measured.
3. When a premise expires, add `superseded_by`; never edit the body to look
   current.

## Other rules

1. **Single source of truth.** Each term, type, message, constant and policy is
   defined in exactly one place. Everywhere else links to it.
2. **One concept per page.**
3. **Mermaid only** for diagrams.
4. **Consistency sweep on every spec edit** (the `spec` skill): the component
   pages, the other workflows, the cross-cutting pages and the terminology must
   still agree.
5. **No hand-written index tables.** Query the frontmatter with mdvs, or rely on
   the folder listing.
6. **Frontmatter is a schema.** Schema inference is off: a new field is added to
   `mdvs.toml` by hand, as a decision.
7. **Personal notes** go in `*.local.md`, which is gitignored.

## For agents

- Search before you read: `mdvs search "<question>" wiki`. Fall back to grep for
  an exact symbol.
- Trust a page as far as its `status` says.
- Write decisions to today's log as they are made (the `log` skill).
- Recommend with sources: proposal, why, based on, assumptions, tools.
  Open-source tools by default.
- Never set `created` or `updated` by hand; set `verified_at` only after
  comparing the page with the code at that commit.
- The code wins. If a page and the code disagree, say so; do not change the code
  to match an outdated page without asking.

## Other parts

### Readiness

`readiness/<area>-<aspect>.md`: living pages, one per production aspect, with
its `level` and whether it is `critical` (the `readiness` skill, which also
holds the format for recommendations). A turn that changes them needs today's
log, as for `spec/`.

### Runbooks and post-mortems

`runbooks/`: living pages on what to do when something breaks. `post-mortems/`:
records of incidents and what changed because of them, with a `severity`.
Post-mortems are blameless, and each action they list is a mechanical check
where possible. Templates in the `spec` skill.

### Explainers

`docs/internalize/<slug>.html`, outside the wiki: one per change, written by the
`internalize` skill when the human asks for it.

### The book

The user documentation is the mdBook in `../book/`. It is **derived** from this
wiki: when the two disagree, the wiki is right, and the chapter is fixed.
Chapters are re-checked like pages, against their sources
(`../book/sources.toml`).

### The wiki audit

The `wiki-audit` skill and its `wiki-auditor` agent do the re-check of
[keeping the wiki true](#keeping-the-wiki-true) on the pages `just wiki-stale`
lists.
