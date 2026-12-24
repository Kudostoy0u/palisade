#!/bin/bash
# Wait for something without a loop of your own: one program that looks every 30 seconds, instead of one `sleep 5` after another.
#   tools/wait_for.sh file PATH            until the file exists and has not grown for one look
#   tools/wait_for.sh gone PID...          until these processes have ended
#   tools/wait_for.sh line FILE REGEX      until a line of FILE matches; prints it
# Options first: --every SECONDS (30 or more)   --max MINUTES (30). Exit 0 it is there, 1 not within that time.
# Your own job (docs/OPERATIONS.md, rule 1): start it with its output in a log in your own folder and a last line `END <exit code>`, then, in the same turn,
#   tools/wait_for.sh --max 4 line LOG '^END'
# Not there yet: the same call again. Do not end your turn to wait, except when it will surely last over 45 minutes.
E=30; M=30; while :; do case "${1:-}" in --every) E=$2; shift 2 ;; --max) M=$2; shift 2 ;; *) break ;; esac; done
[[ "$E" =~ ^[0-9]+$ ]] && [[ "$M" =~ ^[0-9]+$ ]] && [ $# -ge 2 ] || { sed -n 2,9p "$0"; exit 2; }; [ "$E" -ge 30 ] || [ -n "${PAL_TEST_FAST:-}" ] || E=30
k=$1; shift; end=$(( $(date +%s) + M * 60 )); last=-1
while :; do
  case "$k" in
    file) if [ -e "$1" ]; then n=$(stat -f %z "$1"); [ "$n" != "$last" ] || { echo "$1 is there, $n bytes"; exit 0; }; last=$n; fi ;;
    gone) a=; for p in "$@"; do kill -0 "$p" 2>/dev/null && a=1; done; [ -n "$a" ] || { echo "ended: $*"; exit 0; } ;;
    line) [ ! -f "$1" ] || ! l=$(grep -m1 -E -- "$2" "$1") || { printf '%s\n' "$l"; exit 0; } ;;
    *) sed -n 2,9p "$0"; exit 2 ;;
  esac
  [ "$(date +%s)" -lt "$end" ] || { echo "wait_for: not within $M minutes" >&2; exit 1; }; sleep "$E"
done
