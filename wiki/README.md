# Project wiki

The project's source of truth for design: plain Markdown, written for the agents
working on it and readable by people. `just docs-check` validates it,
`just docs-search "<query>"` searches it by meaning.

## Reading it

- **Living pages** (`spec/`) describe the system as it is now. Start from
  `spec/terminology.md` and `spec/architecture.md`.
- **Records** (`log/`, `assessments/`) describe a moment and are not current
  state. Their outcome is in `spec/`.
- **`status`** says how far to trust a living page: `validated` was checked
  against the code at `verified_at`; `review` is complete but unchecked; `draft`
  may be wrong; `deprecated` is on its way out; `superseded` points to its
  replacement.
- If a page and the code disagree, say so; the code is what runs.

## Writing it

Before writing the first page of a kind this wiki does not have yet, or when
unsure where something goes, read
[the wiki guide](../docs/conventions/wiki-guide.md). It says what each folder
holds, the fields of each kind of page, and the rules for links, dates and the
log.

**A folder is created with its first page.** No empty folders, no placeholder
pages.
