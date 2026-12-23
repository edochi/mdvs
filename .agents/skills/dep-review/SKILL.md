---
name: dep-review
description: Periodic dependency review — advisories, outdated packages by semver class, licences, sources, and build-time code surface. Manual-invoke only (monthly is a good default). Language overlays supply the actual commands.
disable-model-invocation: true
---

# dep-review

A supply-chain checklist. The commands differ per language; each language's
conventions (named in `AGENTS.md` under _Conventions (<lang>)_) list their own
under "Dependency review". The steps and the report do not.

## Steps

1. **Advisories.** Run the advisory scanners. Report only advisories **not**
   already in the ignore lists. For each: id, package, severity, the dependency
   path that pulls it in, whether a fixed version is reachable, whether the
   package is actually compiled or only present in the lockfile, and whether it
   is dev-only. Recommend: update, ignore with a reason, or investigate.
2. **Outdated packages**, grouped by semver class:
   - patch: usually safe; propose applying them;
   - minor: read the changelog for breaking behaviour;
   - major: flag for a human decision; never auto-apply.
3. **Licences.** Any new licence outside the allow list: identify it, say
   whether it is commercially safe, recommend allow, exception or replace.
4. **Sources.** Every dependency from the expected registries. Flag git
   dependencies and unknown registries; a git dependency should be pinned by
   revision, never by branch.
5. **Surface.** Total package count, packages that run code at build time, and
   new transitive dependencies since the last review.

## Ignore entries

An ignore entry's reason must be self-contained: the package, the path that
pulls it in, and the condition for removing it ("revisit when <parent> drops
it"). Never cite a work item or merge request in the config: those move, and the
config outlives them. Re-check every existing ignore on each review.

## Report

| Category         | Status | Action needed |
| ---------------- | ------ | ------------- |
| Advisories       |        |               |
| Outdated (patch) |        |               |
| Outdated (minor) |        |               |
| Outdated (major) |        |               |
| Licences         |        |               |
| Sources          |        |               |
| Surface          |        |               |

After any update, run the full gate (`just gate`). Changes to ignore lists are
explained in the report: what changed and why.
