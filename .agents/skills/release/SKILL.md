---
name: release
description: Release process for mdvs. Use when the user asks to make a release (patch, minor, major, or release candidate), or when a release failed.
---

# release

A release is one workflow, `Version Bump`, started on `main`. It bumps the
version, publishes to crates.io, and pushes a tag that builds the binaries and
the GitHub Release. There is no release branch and no release PR. How the parts
work is in [the release page](../../../wiki/spec/delivery/release.md): read it
first.

**Publishing to crates.io cannot be undone.** Start the workflow only when the
user has confirmed the exact version in this conversation.

## 1. Check that `main` is ready

```bash
git switch main && git pull --ff-only
git status --short                                      # must be empty
gh run list --workflow CI --branch main --limit 1       # must be green, on HEAD
gh run list --workflow Nightly --limit 1                # the real-model tests
gh pr list --state open                                 # anything meant to go in?
```

If `crates/tomljson/` changed since the last tag, its version must already be
raised in its `Cargo.toml`; the workflow does not do it:

```bash
git diff --stat "$(git describe --tags --abbrev=0)" -- crates/tomljson
```

## 2. Agree on the version

```bash
cog bump --dry-run --auto      # or --patch, --minor, --major
git log --oneline "$(git describe --tags --abbrev=0)"..HEAD
```

`--auto` picks the level from the commit types. Show the user the version and
what it contains, recommend a level, and wait for a yes.

| Level   | Use for                |
| ------- | ---------------------- |
| `patch` | bug fixes              |
| `minor` | new features           |
| `major` | breaking changes       |
| `auto`  | let the commits decide |

For a release candidate, add a prerelease label (`pre`), such as `rc`.

## 3. Start it

```bash
gh workflow run bump.yml --ref main -f level=<level>    # add -f pre=rc for a candidate
gh run list --workflow "Version Bump" --limit 1
gh run watch <run-id> --exit-status
```

Never run `cog bump` without `--dry-run` locally, and never push a version tag
by hand: both skip crates.io.

## 4. Follow the binaries

The tag starts the `Release` workflow, which takes about 35 minutes.

```bash
gh run list --workflow Release --event push --limit 1
gh run watch <run-id> --exit-status
```

## 5. Verify

```bash
gh release view v<version>
cargo info mdvs --registry crates-io                    # the version on crates.io
git pull --ff-only                                      # the bump commit
```

Check that the bump changed only the workspace crates' versions in `Cargo.lock`
(`git show HEAD -- Cargo.lock`). Dependency updates belong in a pull request,
never in a release.

## When something fails

| What failed                | State                                   | What to do                                                                              |
| -------------------------- | --------------------------------------- | --------------------------------------------------------------------------------------- |
| `cog bump`, or a publish   | nothing pushed; `tomljson` may be out   | fix the cause and start the workflow again                                              |
| The push, after publishing | on crates.io, not on `main`             | follow the run's summary, or start it again: publishing is skipped, the push is retried |
| The binaries               | on crates.io, tagged, no GitHub Release | rerun the failed jobs; if the code or configuration must change, release a new patch    |

```bash
gh run view <run-id> --log-failed
gh run rerun <run-id> --failed
```

## Changing the configuration

- `cog.toml`: the bump hooks, the changelog and the tag prefix.
- The `dist` metadata in `Cargo.toml` and `crates/mdvs/Cargo.toml`: targets and
  installers. Then run `dist generate`; never edit `release.yml` by hand.
