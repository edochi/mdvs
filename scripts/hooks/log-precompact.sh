#!/usr/bin/env bash
# PreCompact hook: decisions still only in the conversation are written down
# before the conversation is summarized.
#
#   log-precompact.sh claude   (.claude/settings.json)
#   log-precompact.sh codex    (.codex/hooks.json)
#
# A manual compaction with wiki pages changed and no log for today is blocked,
# with the reason; compact again after writing the log. An automatic compaction
# is never blocked (the context is full; blocking would stall the session).
# Claude Code turns this hook's stdout into instructions for the summary, so
# both cases also ask the summary to keep unwritten decisions verbatim.
set -uo pipefail

harness="${1:-claude}"
input="$(cat)"

root="$(git rev-parse --show-toplevel 2>/dev/null)" || exit 0
cd "$root" || exit 0

keep="Keep, verbatim, every decision made in this session that is not yet in wiki/log/, with the user's own words and the reasons, so that it can be written to today's log after the summary."

pending=""
if [ -f scripts/docs-meta.py ] && command -v uv >/dev/null 2>&1; then
  pending="$(uv run --quiet --script scripts/docs-meta.py log-needed 2>&1)" && pending=""
fi

if [ -n "$pending" ] && printf '%s' "$input" | grep -Eq '"trigger"[[:space:]]*:[[:space:]]*"manual"'; then
  reason="Compaction stopped: $pending Then compact again."
  if [ "$harness" = "codex" ]; then
    reason="$(printf '%s' "$reason" | tr '\n' ' ' | sed 's/\\/\\\\/g; s/"/\\"/g')"
    printf '{"continue":false,"stopReason":"%s"}\n' "$reason"
    exit 0
  fi
  printf '%s\n' "$reason" >&2
  exit 2
fi

[ "$harness" = "claude" ] && printf '%s\n' "$keep"
exit 0
