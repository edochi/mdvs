#!/usr/bin/env bash
# One worktree per wave, inside the repository's .worktrees/ folder.
#
#   scripts/wave-worktree.sh new <slug> [base]   create .worktrees/<slug> on branch wave/<slug>
#   scripts/wave-worktree.sh done <slug>         remove it once wave/<slug> is merged
#
# Run from the main checkout or from any wave worktree. The coordinator runs
# this, never an implementor or reviewer agent. The repository is an ordinary
# clone; .worktrees/ is ignored by git (.gitignore), so the people working on it never have to know it exists.
set -euo pipefail

die() { printf 'wave-worktree: %s\n' "$*" >&2; exit 1; }
usage() { sed -n '4,5p' "$0" | sed 's/^# *//' >&2; exit 2; }

[ $# -ge 2 ] || usage
cmd="$1"; slug="$2"; base="${3:-}"

# The slug becomes a directory name and a branch name: keep it plain.
[[ "$slug" =~ ^[a-z0-9][a-z0-9._-]*$ ]] || die "slug must match [a-z0-9][a-z0-9._-]* (got '$slug')"

common_dir="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)" \
  || die "not inside a git repository"
[ "$(git --git-dir="$common_dir" rev-parse --is-bare-repository)" = "false" ] \
  || die "expected an ordinary clone, found a bare repository at $common_dir"
[ "$(basename "$common_dir")" = ".git" ] || die "expected the repository at <checkout>/.git, found $common_dir"
root="$(dirname "$common_dir")"   # the main checkout, whichever worktree we run from

g() { git -C "$root" "$@"; }

# A worktree inside the checkout must never be tracked: refuse to run until the
# ignore rule is in place, rather than risk committing a whole second copy.
g check-ignore -q ".worktrees/$slug" || die ".worktrees/ is not ignored; add '/.worktrees/' to .gitignore first"

default_branch="$(g symbolic-ref --quiet --short refs/remotes/origin/HEAD 2>/dev/null || true)"
default_branch="${default_branch#origin/}"
[ -n "$default_branch" ] || default_branch="$(g symbolic-ref --quiet --short HEAD 2>/dev/null || echo main)"

branch="wave/$slug"
dir="$root/.worktrees/$slug"

case "$cmd" in
  new)
    [ ! -e "$dir" ] || die "$dir already exists"
    g show-ref --verify --quiet "refs/heads/$branch" && die "branch $branch already exists"
    base="${base:-$default_branch}"
    g rev-parse --verify --quiet "$base^{commit}" >/dev/null || die "unknown base '$base'"
    mkdir -p "$root/.worktrees"
    # Relative links between the worktree and .git (git 2.48 or later), so the
    # worktree still resolves when the checkout is moved or seen at
    # another path. Older git falls back to absolute links.
    rel=()
    git_ver="$(git --version | awk '{print $3}')"
    if printf '2.48\n%s\n' "$git_ver" | sort -V -C; then
      rel=(-c worktree.useRelativePaths=true)
    else
      printf 'wave-worktree: git %s is older than 2.48; this worktree will break if the checkout moves\n' "$git_ver" >&2
    fi
    git -C "$root" ${rel[@]+"${rel[@]}"} worktree add --quiet -b "$branch" "$dir" "$base"
    printf 'created %s on %s (from %s)\n' "$dir" "$branch" "$base"
    ;;
  done)
    [ -d "$dir" ] || die "no worktree at $dir"
    [ -z "$(git -C "$dir" status --porcelain)" ] || die "$dir has uncommitted changes; commit or discard them first"
    g merge-base --is-ancestor "$branch" "$default_branch" \
      || die "$branch is not merged into $default_branch; merge it first"
    g worktree remove "$dir"
    g branch --quiet -d "$branch"
    printf 'removed %s and branch %s\n' "$dir" "$branch"
    ;;
  *) usage ;;
esac
