#!/usr/bin/env bash
# SessionStart hook (matcher "compact"), for Claude Code and Codex: after the
# conversation is summarized, put today's log back into the context, so the
# agent knows what is already written down and what is not. Both harnesses add
# a SessionStart hook's plain stdout to the context.
set -uo pipefail
cat >/dev/null

root="$(git rev-parse --show-toplevel 2>/dev/null)" || exit 0
cd "$root" || exit 0

today="$(date +%Y-%m-%d)"
printf 'The conversation was just summarized. Decisions are recorded in wiki/log/ (the `log` skill); write any decision from the summary that is not there yet.\n'
shopt -s nullglob
# nullglob drops only an unmatched pattern; the plain path of today's log
# stays even when the file is missing, so keep only the files that exist.
logs=()
for f in wiki/log/"$today".md wiki/log/"$today"-*.md; do
  [ -f "$f" ] && logs+=("$f")
done
if [ "${#logs[@]}" -eq 0 ]; then
  printf 'There is no log for %s yet.\n' "$today"
  exit 0
fi
for f in "${logs[@]}"; do
  printf '\n--- %s ---\n' "$f"
  head -c 6000 "$f"
done
