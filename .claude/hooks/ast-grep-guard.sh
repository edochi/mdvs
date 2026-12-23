#!/usr/bin/env bash
# PostToolUse hook for Edit, Write and MultiEdit: runs the project's ast-grep
# rules (sgconfig.yml at the repository root) over the file that was just
# written and reports every violation back to the agent as additional context.
# The edit has already landed; the agent fixes it in its next turn.
#
# Why: a rule that lives only in prose is re-broken by every new agent. This
# makes structural rules mechanical at the moment the code is written, not at
# review time.
#
# Language-agnostic: ast-grep picks the language from the file extension and
# applies only the rules for it. Files outside the project, files ast-grep
# cannot parse, a missing sgconfig.yml, or a missing ast-grep/jq are no-ops.
#
# Wire: the harness passes the tool-use JSON on stdin. Always exit 0 (a
# PostToolUse hook cannot undo the edit); findings go to stdout as JSON.

set -euo pipefail

command -v jq >/dev/null 2>&1 || exit 0
command -v ast-grep >/dev/null 2>&1 || exit 0

input="$(cat)"
path="$(printf '%s' "$input" | jq -r '.tool_input.file_path // ""')"
[ -n "$path" ] && [ -f "$path" ] || exit 0

root="${CLAUDE_PROJECT_DIR:-$(pwd)}"
[ -f "$root/sgconfig.yml" ] || exit 0

# Only this repository: an agent working from here may also edit a sibling
# repository whose rules are its own.
case "$path" in
  "$root"/*) ;;
  *) exit 0 ;;
esac

# Cap on how many findings are fed back, so one bad file does not flood the context.
max_findings=40

report="$(cd "$root" && ast-grep scan --config sgconfig.yml --report-style short "$path" 2>/dev/null || true)"
errors="$(printf '%s\n' "$report" | grep -cE ': error\[' || true)"
warnings="$(printf '%s\n' "$report" | grep -cE ': warning\[' || true)"

if [ "${errors:-0}" -eq 0 ] && [ "${warnings:-0}" -eq 0 ]; then
  exit 0
fi

context="ast-grep: ${errors} error(s), ${warnings} warning(s) in ${path#"$root"/}. Errors violate the agent contract and must be fixed before you report; warnings on lines you did not add are legacy and may stay.
$(printf '%s\n' "$report" | grep -E ': (error|warning)\[' | head -n "$max_findings")"

jq -n --arg ctx "$context" '{hookSpecificOutput: {hookEventName: "PostToolUse", additionalContext: $ctx}}'
