---
status: review
created: 2026-12-23
updated: 2026-12-23
covers:
  - "crates/mdvs/src/main.rs"
---

# Logging and tracing

How mdvs reports what it is doing. Read this before adding instrumentation.

mdvs is a CLI, so there are two channels, and they do not mix:

- **stdout** carries the command's result, in the format the user asked for.
- **stderr** carries diagnostics, through `tracing`. Off unless the user passes
  `--logs info|debug|trace`; `init_tracing` in `main.rs` installs the
  subscriber, filtered to the `mdvs` crate.

There are no metrics and nothing leaves the machine.

## Spans

- Every command's `run()` has `#[instrument(name = "<command>", skip_all)]`,
  named as the user types it.
- A pipeline step below it has its own span: `info` when a user would recognise
  the step (`scan`, `infer`, `write_index`), `debug` for internals
  (`read_config`, `infer_paths`).
- A span entered once per file or per chunk is `debug` or `trace` (`embed`,
  `chunk`).
- Always `skip_all`, then name the fields worth having. An argument recorded by
  default can be a whole document.

## Events

| Level   | When                                        | Example                         |
| ------- | ------------------------------------------- | ------------------------------- |
| `error` | not used: a failure is returned as an error |                                 |
| `warn`  | mdvs skipped or worked around something     | `failed to read file, skipping` |
| `info`  | a step finished, with its counts            | `scan complete` with `files`    |
| `debug` | internal decisions, useful while developing |                                 |
| `trace` | per item, high volume                       |                                 |

- **Named fields, never text built with values:**
  `info!(files = files.len(), "scan complete")`.
- Use `Display` for what a user reads (`path = %path.display()`), `Debug` for
  internals.
- **Never log document content or frontmatter values.** Log a path, a count or a
  size.

A problem the user must act on belongs in the command's output, not only in a
log that is off by default.

## Related documents

- [Architecture](../architecture.md)
- [Output types](../components/output.md)
