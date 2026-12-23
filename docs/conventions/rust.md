# Rust conventions

The rules for Rust code in this repository, for every agent that designs, writes
or reviews it: the designer decides where code goes with them, the implementor
writes to them, and the reviewers check them one by one. Rules that agents break
often have a pair of bad and good code in
[`rust-examples.md`](rust-examples.md); read both.

clippy (the lint table in `Cargo.toml`) and the structural rules in
`rules/ast-grep/rust/` enforce part of this mechanically. This file explains the
intent, and covers what a lint cannot express.

## Errors

- `tomljson` is a library: it returns a typed error enum. The variant names the
  failure; its message carries the diagnostic context (key path, offset, value).
- `mdvs` is a CLI: commands and I/O return `anyhow::Result`, with
  `anyhow::Context` saying what was being done. A failure a caller must tell
  apart (a violation, a missing index) is an enum variant, not an error string.
- Propagate with `?`. Never map an error to a string; never replace a parse
  failure with a default (`.parse().unwrap_or(0)` hides a malformed input until
  it fails far away).
- Test the specific error variant, not "is an error".

## Types: make the illegal state unrepresentable

- **Enums for every runtime choice**, with exhaustive matches: no `dyn Trait`,
  and no catch-all `_ =>` over our own enums, so a new variant fails to compile
  until every site handles it.
- **Newtypes for ids and units that can be swapped**: two strings can change
  places silently, two newtypes cannot.
- **Name intermediate data.** A struct, not an unnamed tuple or a raw `HashMap`
  passed between functions.
- **`From` for infallible conversions**; a constructor when it needs more
  inputs.
- **Never drop data silently.** A value that does not fit the target type is
  serialised to JSON or reported, never stored as NULL.

## Ownership

- Parameters take `&str` over `String` and `&[T]` over `Vec<T>`; return
  `Cow<str>` when only some inputs need an allocation.
- A `.clone()` added to satisfy the borrow checker is a sign to reconsider the
  data flow.
- `unsafe` carries a `// SAFETY:` comment stating the invariant.

## Persistence formats

- `mdvs.toml` is the user's file: a change to its shape keeps old files
  readable, or is a breaking change that a human decides.
- `.mdvs/` can always be rebuilt, so a change to the index layout is detected
  through the build metadata and forces a rebuild; it never misreads an old
  index.
- A field name from the user can collide with an internal column: check the
  internal prefix when adding one.

## Constants

- Every limit, threshold, size and duration is a named `const` with a doc
  comment saying what it bounds and why that value. Tests derive their values
  from the same constants, never retype them.

## Testing

- Unit tests inline (`#[cfg(test)] mod tests`); integration tests in `tests/`.
- Serialisation is tested by round trip: encode, decode, compare.
- Real-model tests are `#[ignore = "..."]` with the reason, so the default run
  needs no network.
- **No wall-clock sleeps in tests.** Wait on the condition (a channel, a
  notification, a polled predicate with a deadline) or use
  `#[tokio::test(start_paused = true)]`.
- A test that waits on a log line first proves the log level shows that line;
  otherwise an absence check passes vacuously.
- A permanently failing reproduction test goes in its own test binary, marked
  `#[ignore = "reproduces <bug>; un-ignore with the fix"]`, so it does not hide
  the main suite's signal.

## The red-then-green proof

A test offered as proof of a fix or a guard must be able to fail. Before
reporting it:

1. Neutralise the fix (revert the line, invert the guard).
2. Run the test and record the actual failing values.
3. Restore the fix and run it green.
4. Put both observations in the report.

If the test still passes under the mutation, discard the fixture: it does not
discriminate. Common dodges to avoid: a replacement string shorter than the
original, a loop that runs once, ASCII-only text when the bug is about bytes
versus characters, an assertion on `is_ok()` alone. If no seam exists to inject
the fault, report "untestable, and why"; never fabricate one.

## Structure: where code goes

A reader must find the entry point and the owner of each piece of behaviour
without help. The compiler and clippy see little of this (clippy's
`too_many_arguments` and rustc's `dead_code`), so the designer applies these
rules when deciding where a change goes, and the reviewers' conventions and
structure lenses check them on the code.

- **Behaviour lives with its data.** A function that works on one type's fields
  is a method in that type's `impl`, not a free function beside it. Free
  functions are for operations across several types.
- **A constructor belongs to its type:** `PriceList::load(path)`, or
  `impl FromStr for Sku` / `impl TryFrom<RawOrder> for Order`, never a free
  `load_price_list(path)`.
- **Many arguments mean a missing type.** A function fed field by field from one
  struct belongs on that struct, or takes it whole.
- **One definition, then reuse.** A pattern used in several places is a newtype
  with `FromStr` (or one `LazyLock<Regex>`), not the same literal again; errors
  are `thiserror` variants, not hand-written `Display` impls.
- **One source for a fact shared across languages.** A file name, a line format
  or a list of states used by Rust and by a script is defined once, on one side,
  and the other side gets it from there.
- **Modules by concern.** When modules cluster around one concern, make it a
  module directory or a crate of the workspace, so the tree shows the design.
- **No dead code.** rustc reports unused private items; a `pub` item that only
  tests use is dead too, and goes with its tests.

## Style

- Imports at the top; rename on import when names clash, and no wildcard
  imports.
- `#[expect(lint, reason = "...")]`, never `#[allow]`.
- `///` docs on public items explain what and how; `//` comments explain why.
  Comments are timeless: no ticket ids, no wave names, no history ("previously",
  "used to"); history belongs in the commit log.
- Let the ecosystem do the work: derive `serde` instead of walking JSON by hand,
  use the type system instead of runtime checks. An existing bad precedent
  elsewhere in the tree is not a defence.

## Dependency review

Each finding goes into the review record with the package, the dependency path
that pulls it in, and a decision (upgrade, replace, accept with a reason and a
revisit date).

- **Advisories:** `cargo deny check advisories` (and `cargo audit` as a second
  source). Every ignore in `deny.toml` carries the advisory id, the reason and
  the condition for removing it.
- **Outdated, by semver class:** `cargo outdated --workspace` (or
  `cargo update --dry-run`). Patch and minor updates are routine; a major update
  is a work item of its own.
- **Duplicates:** `cargo tree --duplicates`. Two versions of a crate whose types
  cross a boundary compile into two incompatible types; `deny.toml`
  `multiple-versions` keeps the count visible.
- **Licences:** `cargo deny check licenses` against the allow-list in
  `deny.toml`. A new licence is a human decision, recorded in the review, never
  a silent addition to the list.
- **Sources:** `cargo deny check sources`. Only the expected registries; a git
  dependency is pinned by `rev`, never by branch, and has a written reason and
  an owner.
- **Build-time code surface:** crates with a `build.rs` or proc macros run code
  at build time. List them (`cargo metadata` plus a grep for
  `build =`/`proc-macro = true`) and review new ones like any code you would
  execute.
