---
name: spec
description: Conventions for writing and reviewing pages in the project wiki (wiki/) — living pages that describe the system now, records that describe a moment — with their frontmatter, the three axes of spec/ (components, workflows, cross-cutting areas), the status lifecycle, the consistency sweep, and templates. Apply when creating or modifying specs, workflows, assessments, or any other wiki page.
---

# spec

`wiki/` is the project wiki: the authoritative description of the system,
written for agents and readable by people. This skill is the working checklist.
The full reference (layout, fields, dates, links) is
[the wiki guide](../../../docs/conventions/wiki-guide.md): read it before the
first page of a kind the wiki does not have yet. A folder is created with its
first page. Code and spec disagreeing is a bug in one of them; find out which
before changing either.

## Two kinds of page

- **Living pages** (`spec/`, and any other living folder the project has)
  describe the system now and change with it.
- **Records** (`log/`, `assessments/`, and any other record folder) describe a
  moment. A later change adds `superseded_by:` to the frontmatter and one line
  under the title, or a new record; the body stays as written.

The folder is the page's type. There is no `type` field.

**Records are never the blueprint.** An agent that implements, reviews or
answers "how does it work" reads the living pages, not the records. A record
says how the project got somewhere; what it decided must already be written in
`spec/` (see _After an assessment_). A living page may link a record for the
history ("argued in [the assessment](...)"), never for something the reader
needs in order to act: a list, a value, a rule, a precondition.

## Three axes in spec/

```text
wiki/spec/
├── terminology.md         # every term and type name, defined once
├── architecture.md        # the component map
├── domain/                # scope, non-functional requirements
├── commands/<name>.md     # one page per CLI command, named like it
├── components/<name>.md   # VERTICAL: one component (state, messages, config, constants)
├── workflows/<name>.md    # SEQUENCES across components
└── protocols/ data/ identity/ security/ infrastructure/ delivery/
    observability/ operations/ testing/   # CROSS-CUTTING: one concern, system-wide
```

- A **command** page says what one CLI command does: its pipeline, flags, output
  struct and errors.
- A **component** page says what one subsystem of the crate is.
- A **workflow** page says how components cooperate in one sequence.
- A **cross-cutting** page says how the whole system handles one concern, in the
  folder of its area: token lifetime in `identity/sessions.md`, the backup
  schedule in `data/backups.md`, retries in `operations/`.
- **One fact, one place.** The policy lives on the cross-cutting page; the
  component that implements it links there
  (`validates tokens as described in [sessions](../identity/sessions.md#revocation)`)
  and does not restate it.

File names are lowercase kebab-case.

## Frontmatter

Every page except `wiki/README.md` has frontmatter, with `created` and `updated`
(set by the pre-commit hook, never by hand). `wiki/mdvs.toml` is the schema. On
a living page:

| Field           | Who sets it                             | Rule                                                                                    |
| --------------- | --------------------------------------- | --------------------------------------------------------------------------------------- |
| `status`        | you                                     | `draft`, `review`, `validated`, `deprecated` or `superseded`                            |
| `covers`        | you, on `spec/` pages                   | globs of the code the page describes, from the repository root; `[]` if none            |
| `verified_at`   | whoever compares the page with the code | the commit whose code the page was compared with, **quoted**; required when `validated` |
| `superseded_by` | you                                     | the replacing page; required when `superseded`                                          |

Moving a page to `validated` means comparing it with the code at a commit and
writing that commit in `verified_at`. To keep it true afterwards,
`just wiki-stale` lists the pages whose covered code changed (the wiki guide,
_Keeping the wiki true_).

An assessment adds `based_on`: the log entries (with anchors) and pages the
decision rests on.

## Rules

- **Single source of truth.** Each term, struct, message, constant or policy is
  defined in one place. Everywhere else links to it.
- **`spec/terminology.md` is authoritative** for names. A new term goes there
  first.
- **Mermaid for every diagram**, never ASCII art.
- **Relative Markdown links only**, `[Timeouts](../operations/timeouts.md)`. No
  `[[wikilinks]]`: `docs-meta` rejects them, and `lychee` checks every link and
  anchor.
- **Related documents** footer with relative links.
- **Records stay dated.** Write "as of <date>", never "currently". Record the
  commit the claims were checked against.
- **Every spec change has a log entry the same day** (the `log` skill): what was
  decided and why.

## Log entry or assessment?

A decision is **large**, and gets an assessment (linked from the log entry),
when any of these holds; otherwise the log entry is enough:

| Test                                                                                                  | Example                             |
| ----------------------------------------------------------------------------------------------------- | ----------------------------------- |
| hard to reverse: a data schema, a wire format, a public API, a vendor, infrastructure that holds data | the database engine                 |
| several real options were compared                                                                    | gRPC against HTTP with JSON         |
| it needed evidence: a benchmark, a prototype, research, a licence check                               | the load test that picked the queue |
| it touches a critical aspect (data, identity, security, delivery)                                     | token lifetime                      |
| someone outside the conversation must agree                                                           | data residency                      |

Propose the size with the decision ("large: hard to reverse"); the human may
overrule. When unsure, start with the log entry; it can be promoted later.

### After an assessment

An assessment is the detailed record of a study: the question, the options, what
was measured, what was decided. Once the human decides, carry the outcome into
the living pages in the same change:

1. Write the decision where it applies: the chosen value, list or rule in its
   component, workflow or cross-cutting page, and new terms in terminology. The
   page states it in full; it does not say "see the assessment".
2. Optionally link the assessment from there, as history.
3. Fill the assessment's **Carried into** section with the pages changed.

Test: delete `wiki/assessments/` in your head. If an agent could no longer build
or check the system from `spec/` alone, something was not carried over.

## The consistency sweep (every spec edit)

Before finishing any spec change, check it against:

1. **Component pages**: does the text use fields, states or messages that do not
   exist there?
2. **Cross-cutting pages**: does it restate or contradict a policy defined once
   elsewhere?
3. **Other workflows**: does this flow contradict a transition described
   elsewhere?
4. **Terminology**: is every term used as defined?

Then extract: new data structures move to the component page; new policies to
their cross-cutting page; new terms to terminology. Finally run
`just docs-check`.

## Templates

Copy from `templates/` next to this file; fill every placeholder; leave
`created`/`updated` to the hook.

| Template                   | Copy to                                                     |
| -------------------------- | ----------------------------------------------------------- |
| `templates/living-page.md` | any other living page (a cross-cutting `spec/<area>/` page) |
| `templates/command.md`     | `wiki/spec/commands/<name>.md`                              |
| `templates/component.md`   | `wiki/spec/components/<name>.md`                            |
| `templates/workflow.md`    | `wiki/spec/workflows/<name>.md`                             |
| `templates/assessment.md`  | `wiki/assessments/YYYY-MM-DD-<slug>.md`                     |

Daily logs have their template in the `log` skill.

## Other kinds of page

Each comes with a piece of the project's setup; a project without the piece has
no subsection for it.

### Runbooks and post-mortems

`runbooks/` are living pages (`templates/living-page.md`); `post-mortems/` are
records, `templates/post-mortem.md` copied to
`wiki/post-mortems/YYYY-MM-DD-<slug>.md`.

### Readiness

Readiness pages have their template in the `readiness` skill.

### Explainers

Explainers in `docs/internalize/` are written by the `internalize` skill.

### The book

The user documentation (`book/`, an mdBook) is derived from the wiki and is
never a source. Its conventions are in the `book` skill. `docs/spec/` holds only
the archived specs and TODOs: history, never the current design.
