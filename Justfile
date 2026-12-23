# Task runner. The recipes are the documentation of how to do things here: run
# `just` for the index. The reason for a flag that is not obvious is next to it.

set shell := ["bash", "-euo", "pipefail", "-c"]

# Builds and tests run under a memory ceiling, so a runaway one cannot freeze
# the machine. Absolute, so it works from any directory.
memguard := quote(justfile_directory() / ".claude/hooks/memguard.sh")

# Parallel build jobs, capped for the same reason.
rust_jobs := env("RUST_GATE_JOBS", "4")

# The deterministic mock embedder: no network and no model in the tests.
rust_features := "--features testing-mocks"

# rustfmt.toml uses unstable options, so formatting needs a nightly. The pin is
# in one file, which CI reads too. Bump deliberately.
rustfmt_toolchain := `cat rustfmt-toolchain`

# Keep in sync with .pre-commit-config.yaml.
prettier := "npx --yes prettier@3.6.2"

# List every recipe.
default:
    @just --list --unsorted

# --- The gate -------------------------------------------------------------------

[doc("The full gate: wiki, structural lint, markdown, Rust. CI runs this.")]
gate: docs-check lint-ast-test lint-ast check-md rust-gate

# --- Rust -----------------------------------------------------------------------

# Every Rust check, in the order that fails fastest.
rust-gate: rust-fmt-check rust-lint rust-test-counted rust-check

# Format with the pinned nightly.
rust-fmt:
    cargo +{{ rustfmt_toolchain }} fmt --all

# Check formatting without rewriting anything.
rust-fmt-check:
    cargo +{{ rustfmt_toolchain }} fmt --all -- --check

alias fmt := rust-fmt
alias fmt-check := rust-fmt-check

# Clippy with warnings as errors.
rust-clippy:
    {{ memguard }} cargo clippy --workspace --all-targets {{ rust_features }} --keep-going -j {{ rust_jobs }} -- -D warnings

# Clippy, then the dependency policy (deny.toml).
rust-lint: rust-clippy
    cargo deny check

# Tests; arguments go to cargo, e.g. `just rust-test -p tomljson`.
rust-test *args='':
    {{ memguard }} cargo test --workspace {{ rust_features }} -j {{ rust_jobs }} {{ args }}

# A run that executes nothing also exits 0, so the count is checked.
[doc("Every test; zero tests run is a failure.")]
rust-test-counted:
    #!/usr/bin/env bash
    set -euo pipefail
    log="$(mktemp)"
    trap 'rm -f "$log"' EXIT
    {{ memguard }} cargo test --workspace {{ rust_features }} -j {{ rust_jobs }} 2>&1 | tee "$log"
    passed="$(sed -n 's/^test result: [a-zA-Z]*\. \([0-9]*\) passed.*/\1/p' "$log" | awk '{ s += $1 } END { print s + 0 }')"
    echo "rust-test-counted: passed=$passed"
    if [ "$passed" -eq 0 ]; then
      echo "rust-test-counted: no test ran; zero tests is not a pass" >&2
      exit 1
    fi

[doc("The whole workspace compiles with the committed lockfile.")]
rust-check:
    {{ memguard }} cargo check --workspace --all-targets {{ rust_features }} --locked --keep-going -j {{ rust_jobs }}

[doc("Check each crate with no default features and with all features (nightly in CI).")]
rust-feature-matrix:
    #!/usr/bin/env bash
    set -euo pipefail
    # Assigned first: a failure inside `for x in $(...)` does not trip `set -e`.
    pkgs="$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[].name')"
    [ -n "$pkgs" ] || { echo "rust-feature-matrix: no packages found" >&2; exit 1; }
    for pkg in $pkgs; do
      echo "== $pkg (no default features)"
      {{ memguard }} cargo check -p "$pkg" --all-targets --no-default-features -j {{ rust_jobs }}
      echo "== $pkg (all features)"
      {{ memguard }} cargo check -p "$pkg" --all-targets --all-features -j {{ rust_jobs }}
    done

# Too slow and networked for the gate: runs every night in CI. One test runs
# first, alone, to fill the model cache: with an empty cache, parallel tests all
# start the same download and fail on its lock file.
[doc("The real-model tests (downloads the model from Hugging Face).")]
e2e:
    {{ memguard }} cargo test -p mdvs {{ rust_features }} -j {{ rust_jobs }} --lib -- --ignored --exact index::embed::tests::load_from_config
    {{ memguard }} cargo test --workspace {{ rust_features }} -j {{ rust_jobs }} -- --ignored

# Run mdvs from source, e.g. `just mdvs check example_kb`.
mdvs *args:
    cargo run -p mdvs -- {{ args }}

# --- Wiki and documentation ----------------------------------------------------

# mdvs checks the frontmatter, docs-meta what a schema cannot express (dates
# against git, conditional fields), lychee every local link and anchor. Offline,
# so an external site cannot fail the gate. The installed mdvs is used, not the
# one being changed: a bug in progress must not break the wiki check.
[doc("Check the wiki and the book: schema, dates, links.")]
docs-check:
    mdvs check wiki --no-update
    uv run --quiet --script scripts/docs-meta.py check
    lychee --offline --include-fragments --no-progress wiki docs/conventions book/src

# Search the wiki by meaning.
docs-search query:
    mdvs search "{{ query }}" wiki

# With a base revision, only what the change touches, plus the changed files no
# page covers.
[doc("List the wiki pages and book chapters to re-check against the code.")]
wiki-stale base='':
    uv run --quiet --script scripts/docs-meta.py stale \
      {{ if base != '' { '--since ' + base } else { '' } }} \
      --ignore 'Justfile' --ignore 'scripts/**' --ignore 'rules/**' \
      --ignore 'sgconfig.yml' --ignore 'example_kb/**' --ignore 'assets/**'

# A report: it never fails, because releasing is a human decision.
[doc("Print the production readiness table.")]
readiness *args='':
    uv run --quiet --script scripts/docs-meta.py readiness {{ args }}

# Serve the user documentation locally.
book:
    mdbook serve book/ --open

# Hard-wrap markdown at 80 columns (defaults to every tracked .md).
fmt-md *args:
    {{ prettier }} --write {{ if args == "" { "'**/*.md'" } else { args } }}

# Report which markdown files prettier would rewrite, without touching them.
check-md *args:
    {{ prettier }} --check {{ if args == "" { "'**/*.md'" } else { args } }}

# --- Structural lint ------------------------------------------------------------

# Test the ast-grep rules against their valid and invalid snippets.
lint-ast-test:
    ast-grep test --skip-snapshot-tests

# Scan a path (default: the whole tree) with every ast-grep rule.
lint-ast path=".":
    ast-grep scan {{ path }}

# Hits per rule: the baseline to write in a new warning rule's note.
lint-ast-baseline path=".":
    { ast-grep scan {{ path }} --json=stream || true; } | jq -r '.ruleId' | sort | uniq -c | sort -rn
