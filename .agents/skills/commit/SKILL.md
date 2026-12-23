---
name: commit
description: Use when committing, pushing or opening a pull request. Covers branches, the commit workflow, conventional commits, and what needs the human's word.
---

# Commit & Branching Conventions

## Branching

**Never push directly to `main`.** All work goes through feature branches + PRs.

- One branch per issue or feature: `feat/description`, `fix/description`,
  `docs/description`. A wave has its own: `wave/<slug>`, created by
  `scripts/wave-worktree.sh`.
- Branch off `main`
- Merge via PR (regular merge, not squash)

## When to Commit

**Commit and push freely on a work branch**, for work the user asked for,
without asking each time. Say in the conversation what was committed. Never
commit on `main` or push to it.

## Before Committing

- Check that today's log (`wiki/log/`) has the decisions behind the change.
- `just gate` is green. The pre-commit hooks run part of it again.
- Grep the staged diff for issue numbers and wave names in code or comments.

## Commit Workflow

Run `git add`, `git commit`, and `git push` as **separate commands** — never
chained together.

### Staging

- Stage specific files by name — never use `git add -A` or `git add .`
- Don't stage files that contain secrets (`.env`, credentials)

### Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/) format. A
`commit-msg` hook (cocogitto) enforces this.

Format: `<type>[optional scope]: <description>`

Types: `feat`, `fix`, `refactor`, `docs`, `test`, `chore`, `ci`, `perf`, `style`

```bash
git commit -m "$(cat <<'EOF'
feat: add enum constraints on string fields
EOF
)"
```

### Pull Requests

After pushing a work branch, open or update its PR to `main`. Use `gh pr create`
with a clear title and summary. CI must pass before merging. Use regular merge
(not squash).

**Never merge a pull request unless the user asks for that merge.** Reviewing
and merging is their gate.

## Safety Rules

- Never push directly to `main`
- Never amend, force-push, or skip hooks — unless the user explicitly asks
- Never rebase interactively (`git rebase -i`)
- If a pre-commit hook fails, fix the issue and create a **new** commit (don't
  amend)
