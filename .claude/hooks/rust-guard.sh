#!/usr/bin/env bash
# PreToolUse guard for Bash calls that run cargo.
#
# Registered in .claude/settings.json as a PreToolUse hook with matcher "Bash".
# Reads the hook payload (JSON) on stdin. Exit 2 blocks the call and sends
# stderr back to the agent; exit 0 lets it through.
#
# It refuses a cargo build/test/check/clippy/run/bench/fuzz that:
#   1. has no Bash `timeout` set     (a hung build otherwise blocks forever);
#   2. runs in the background        (a subagent that has returned is never
#                                     woken when its background command ends,
#                                     so it "parks" waiting for nothing);
#   3. is not wrapped in memguard, when the project has it
#                                    (a runaway build or test binary can
#                                     exhaust memory and freeze the machine);
#   4. names `-p <crate>` that does not exist under the working directory
#                                    (cargo in the wrong repository can report
#                                     "0 tests, exit 0", which looks green).
# `just rust-*` recipes and `just gate` pass check 3: they wrap memguard
# themselves. They still need a timeout and the foreground.
#
# Every refusal message states the rule the agent contract states, so the two
# never disagree.
set -euo pipefail

input="$(cat)"
cmd="$(jq -r '.tool_input.command // ""' <<<"$input")"
timeout="$(jq -r '.tool_input.timeout // empty' <<<"$input")"
background="$(jq -r '.tool_input.run_in_background // false' <<<"$input")"
cwd="$(jq -r '.cwd // empty' <<<"$input")"
[ -n "$cwd" ] || cwd="$PWD"
project="${CLAUDE_PROJECT_DIR:-$cwd}"

# Ignore heredoc bodies and quoted strings (commit messages, echo text), so a
# word like "cargo test" inside a message does not trigger the guard.
scan="$(sed -e '/<<.*EOF/,/^EOF/d' <<<"$cmd" | sed -E "s/'[^']*'//g; s/\"[^\"]*\"//g")"

cargo_re='(^|[;&|[:space:]])cargo([[:space:]]+\+[^[:space:]]+)?[[:space:]]+(build|test|check|clippy|run|bench|nextest|fuzz)([[:space:]]|$)'
just_re='(^|[;&|[:space:]])just[[:space:]]+(rust-|gate([[:space:]]|$))'

if ! grep -Eq "$cargo_re|$just_re" <<<"$scan"; then
  exit 0
fi

refuse() {
  echo "rust-guard: $1" >&2
  exit 2
}

if [ -z "$timeout" ]; then
  refuse "set the Bash tool's timeout parameter on every build or test, and run it in the foreground."
fi

if [ "$background" = "true" ]; then
  refuse "run builds and tests in the foreground with a timeout; a background command does not wake a returned agent."
fi

if [ -x "$project/.claude/hooks/memguard.sh" ] \
  && grep -Eq "$cargo_re" <<<"$scan" && ! grep -Eq 'memguard(\.sh)?[[:space:]]+(.*[[:space:]])?cargo' <<<"$scan"; then
  refuse "wrap cargo in the memory guard: .claude/hooks/memguard.sh cargo <args>, or use a 'just rust-*' recipe."
fi

# -p / --package names must exist below the working directory.
pkgs="$(grep -Eo '(-p|--package)[[:space:]=]+[A-Za-z0-9_-]+' <<<"$scan" | sed -E 's/^(-p|--package)[[:space:]=]+//' || true)"
for pkg in $pkgs; do
  if ! grep -rqsE --exclude-dir=.worktrees --exclude-dir=target --include=Cargo.toml "^name[[:space:]]*=[[:space:]]*\"$pkg\"" "$cwd"; then
    refuse "no crate named '$pkg' under $cwd; cargo here would test nothing and report success. cd to the right repository first."
  fi
done

exit 0
