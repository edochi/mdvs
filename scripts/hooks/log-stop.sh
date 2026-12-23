#!/usr/bin/env bash
# Stop hook, for Claude Code (.claude/settings.json) and Codex (.codex/hooks.json).
#
# A turn that changed wiki/spec/ or wiki/readiness/ pages ends with today's log
# changed too (wiki/log/<today>.md). If not, the agent is sent back once, with
# the reason, to write the decisions down; the second time in the same turn
# (`stop_hook_active`), it may stop, because it may have a good reason (a typo
# fix decides nothing).
#
# Both harnesses read `{"decision":"block","reason":...}` on stdout as "continue
# with this reason as the next prompt", and Codex wants JSON on stdout whenever
# the hook exits 0, hence the `{}` when there is nothing to say.
set -uo pipefail

input="$(cat)"
allow() { printf '{}\n'; exit 0; }
block() {
  local reason
  reason="$(printf '%s' "$1" | tr '\n' ' ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
  printf '{"decision":"block","reason":"%s"}\n' "$reason"
  exit 0
}

root="$(git rev-parse --show-toplevel 2>/dev/null)" || allow
cd "$root" || allow
[ -f scripts/docs-meta.py ] || allow

if printf '%s' "$input" | grep -Eq '"stop_hook_active"[[:space:]]*:[[:space:]]*true'; then
  allow
fi

# Fail closed, once: a check that cannot run must say so, not pass silently.
command -v uv >/dev/null 2>&1 \
  || block "The daily-log check could not run: uv is not installed (https://docs.astral.sh/uv/). Install it, or check by hand that today's decisions are in wiki/log/."

if out="$(uv run --quiet --script scripts/docs-meta.py log-needed 2>&1)"; then
  allow
fi
block "$out"
