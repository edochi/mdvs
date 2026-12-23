#!/usr/bin/env bash
# Run a command, and everything it spawns, under a memory ceiling.
#
#   memguard.sh [-l RSS_LIMIT_MB] [-s SWAP_MB] -- <command...>
#
# The `just rust-*` recipes run every build and test through this script, and
# rust-guard.sh refuses a cargo call that does not.
#
# Why: a runaway build or test can freeze a laptop until a hard reboot, and a
# timeout or a watchdog on the direct child never sees the test binaries the
# build tool spawns. Both backends below cover the whole process tree.
#
# Backends, chosen in this order (MEMGUARD_BACKEND=cgroup|poll forces one):
#   cgroup  Linux with a systemd user session: `systemd-run --user --scope`
#           puts the command in its own cgroup with MemoryMax and
#           MemorySwapMax, and the kernel enforces them. Nothing to poll, and
#           no window between two samples for a fast allocation to slip through.
#   poll    everywhere else (macOS, containers without systemd): the command
#           leads a new process group; four times a second the guard sums the
#           group's RSS and reads swap use, and kills the group with SIGKILL
#           past the RSS limit or when swap grows past the allowed growth.
#
# A killed command exits 137 (or 143 when systemd stops the scope); the guard
# says what happened. Otherwise it exits with the command's own status.
#
# Limits come from the environment, so a machine can tune them without editing
# the script:
#   MEMGUARD_RSS_MB    memory ceiling for the command      (default 6144)
#   MEMGUARD_SWAP_MB   swap it may use (cgroup), or swap
#                      growth allowed (poll)                (default 512)
#   MEMGUARD_POLL_S    poll interval in seconds (poll)      (default 0.25)
# Language overlays cap build parallelism themselves (a jobs variable) before
# calling this wrapper.

set -u

limit_mb="${MEMGUARD_RSS_MB:-6144}"
swap_mb="${MEMGUARD_SWAP_MB:-512}"
poll_s="${MEMGUARD_POLL_S:-0.25}"
backend="${MEMGUARD_BACKEND:-}"

while [ $# -gt 0 ]; do
  case "$1" in
    -l) limit_mb=$2; shift 2 ;;
    -s) swap_mb=$2; shift 2 ;;
    --) shift; break ;;
    *) break ;;
  esac
done
[ $# -gt 0 ] || { echo "memguard: no command given" >&2; exit 2; }

# --- cgroup backend -------------------------------------------------------------

# --expand-environment=no keeps systemd from expanding "$VAR" in the arguments.
scope=(systemd-run --user --scope --quiet --expand-environment=no)

cgroup_available() {
  [ "$(uname -s)" = Linux ] && command -v systemd-run >/dev/null 2>&1 \
    && "${scope[@]}" -p MemoryMax=64M -- true >/dev/null 2>&1
}

if [ -z "$backend" ]; then
  if cgroup_available; then backend=cgroup; else backend=poll; fi
fi

if [ "$backend" = cgroup ]; then
  "${scope[@]}" -p "MemoryMax=${limit_mb}M" -p "MemorySwapMax=${swap_mb}M" -- "$@"
  status=$?
  case "$status" in
    137 | 143)
      echo "memguard: the command was stopped (status $status); it may have passed the memory limit of $limit_mb MB plus $swap_mb MB of swap" >&2
      ;;
  esac
  exit "$status"
fi

# --- poll backend ---------------------------------------------------------------

# Swap in use, in MB, or 0 when it cannot be read.
swap_used_mb() {
  case "$(uname -s)" in
    Linux)
      awk '/^SwapTotal:/ { t = $2 } /^SwapFree:/ { f = $2 } END { print int((t - f) / 1024) }' /proc/meminfo 2>/dev/null || echo 0
      ;;
    Darwin)
      sysctl -n vm.swapusage 2>/dev/null | sed -E 's/.*used = ([0-9.]+)M.*/\1/' | cut -d. -f1 || echo 0
      ;;
    *) echo 0 ;;
  esac
}

# Sum of resident memory (KB) of every process in a group.
group_rss_kb() {
  ps -A -o pgid= -o rss= 2>/dev/null | awk -v g="$1" '$1 == g { s += $2 } END { print s + 0 }'
}

swap_start=$(swap_used_mb)
limit_kb=$((limit_mb * 1024))

# Start the command as the leader of a new process group. In a non-interactive
# shell a background child is never a group leader, so setsid execs in place
# and the child's pid is the group id.
if command -v setsid >/dev/null 2>&1; then
  setsid "$@" &
elif command -v perl >/dev/null 2>&1; then
  perl -e 'setpgrp(0, 0); exec @ARGV or die "memguard: exec: $!\n"' -- "$@" &
else
  echo "memguard: neither setsid nor perl found; watching the direct child only" >&2
  "$@" &
fi
pid=$!
pgid=$pid

peak_kb=0
while kill -0 "$pid" 2>/dev/null; do
  rss_kb=$(group_rss_kb "$pgid")
  [ "$rss_kb" -gt "$peak_kb" ] && peak_kb=$rss_kb
  swap_now=$(swap_used_mb)
  if [ "$rss_kb" -gt "$limit_kb" ] || [ $((swap_now - swap_start)) -gt "$swap_mb" ]; then
    echo "memguard: KILLING group $pgid: rss $((rss_kb / 1024)) MB (limit $limit_mb), swap $swap_now MB (start $swap_start, allowed +$swap_mb)" >&2
    kill -9 -- -"$pgid" 2>/dev/null || kill -9 "$pid" 2>/dev/null
    sleep 0.5
    kill -9 -- -"$pgid" 2>/dev/null
    wait "$pid" 2>/dev/null
    exit 137
  fi
  sleep "$poll_s"
done
wait "$pid"
status=$?
echo "memguard: done, status $status, peak rss $((peak_kb / 1024)) MB, swap $swap_start -> $(swap_used_mb) MB" >&2
exit "$status"
