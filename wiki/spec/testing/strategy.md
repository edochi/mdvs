---
status: review
created: 2026-12-23
updated: 2026-12-23
covers:
  - "crates/*/tests/**"
  - "crates/mdvs/src/index/embed.rs"
---

# Testing

The test tiers, what each one catches, and when it runs.

| Tier           | What it is                                             | Catches                                                  | Runs                      |
| -------------- | ------------------------------------------------------ | -------------------------------------------------------- | ------------------------- |
| Static checks  | rustfmt, clippy, ast-grep, cargo-deny, the wiki checks | style drift, panics in production code, bad dependencies | every commit, every PR    |
| Unit           | `#[cfg(test)]` modules beside the code                 | the logic of one function or module                      | `just gate`               |
| Integration    | `crates/*/tests/`                                      | exit codes, mixed frontmatter formats, round trips       | `just gate`               |
| Real model     | `#[ignore]` tests in `index/embed.rs`                  | a change in the model or its loading                     | `just e2e`, nightly in CI |
| Feature matrix | each crate with no features, and with all              | code that compiles only with the test features           | nightly in CI             |
| By hand        | the commands run on `example_kb/`                      | output that is correct but hard to read                  | when a command changes    |

## Rules

1. **The default run needs no network.** `--features testing-mocks` enables
   `MockEmbedder`, which returns deterministic vectors. It says nothing about
   search quality: only the real-model tier can.
2. **A test must be able to fail.** A test offered as proof of a fix is shown
   red with the fix removed, then green with it.
3. **Zero tests is a failure.** `just rust-test-counted` checks the count.
4. **Fixtures are exact bytes.** Formatters never touch `example_kb/` or
   `crates/mdvs/tests/fixtures/`.

## Related documents

- [Architecture](../architecture.md)
- [Rust conventions](../../../docs/conventions/rust.md#testing)
