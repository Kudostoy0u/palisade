# Sourced by the wrappers: finds a Python 3.11+ (with numpy + Pillow when NEED_IMG=1) and runs a tool from the workspace root.
set -u
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2
export PYTHONDONTWRITEBYTECODE=1
# During a measuring window (tools/quiet.sh, tools/hold.sh quiet) every new start of our tools on this Mac waits here, before any Python starts: long sleeps, hardly any programs.
# Not for the job that is being measured (PAL_HOLD=<its name>) nor for quiet.sh and hold.sh themselves (PAL_NO_WAIT=1).
case "${1:-}" in -h|--help|--status) PAL_NO_WAIT=1 ;; esac      # a question starts no work: it is answered at once, whatever this Mac is doing (sourced without arguments, so $1 is the caller's)
quiet_wait() {
  local h="${PAL_TEST_HOLD:-$HOME/.palisade/hold.json}" t n u told=
  while [ -z "${PAL_NO_WAIT:-}" ] && [ -f "$h" ]; do
    t=$(<"$h"); case "$t" in *'"mode": "quiet"'*) ;; *) return 0 ;; esac
    n=${t#*'"name": "'}; n=${n%%'"'*}; [ "${PAL_HOLD:-}" != "$n" ] || return 0
    u=${t#*'"until": '}; u=${u%%[!0-9]*}; u=$(( ${u:-0} - $(date +%s) )); [ "$u" -gt 0 ] || return 0
    [ -n "$told" ] || { echo "       waiting: this Mac must be quiet for $n, at most $(( u / 60 + 1 )) min more; this starts by itself afterwards" >&2; told=1; }
    sleep $(( u < 15 ? u + 1 : 15 ))
  done
}
quiet_wait
# The owner's laptop (tools/laptop.py): new work waits while its load is high, and nothing starts without the guard. The build box has no such file.
laptop_wait() {
  local f="$HOME/.palisade/laptop" t told= n=0
  while [ -z "${PAL_NO_WAIT:-}" ] && [ -f "$f" ]; do
    t=$(<"$f"); if [ $(( $(date +%s) - ${t%% *} )) -gt 120 ]; then t="${t%% *} noguard the guard of this laptop is not running"; fi
    case "$t" in *" free "*) return 0 ;; esac
    case "${PAL_BOX:-}:$t" in 1:*" remote "*) return 0 ;; esac      # the owner plays: only tools whose work runs on the build box go on
    # the brake holds only the start of new work; the result of a job that has ended comes home (Director, 23 Dec 21:00). remote.sh sets this for that one step
    case "${PAL_RESULT:-}:$t" in 1:*" brake "*|1:*" remote "*) return 0 ;; esac
    [ "$n" -lt 120 ] || { echo "       gave up after 30 min: ${t#* }. Ask the Director, do not work around it." >&2; exit 3; }
    [ -n "$told" ] || { echo "       waiting for the owner's laptop to calm down (${t#* }); this starts by itself" >&2; told=1; }
    n=$((n+1)); sleep 15
  done
}
laptop_wait
py() {
  local want="import sys, tomllib; assert sys.version_info >= (3, 11)" p
  [ "${NEED_IMG:-0}" = 1 ] && want="$want; import numpy, PIL"
  for p in "${PAL_PYTHON:-}" python3 "$HOME/miniforge3/bin/python3" /opt/homebrew/bin/python3 /usr/local/bin/python3; do
    [ -n "$p" ] && command -v "$p" >/dev/null 2>&1 && "$p" -c "$want" >/dev/null 2>&1 && { exec "$p" "$@"; }
  done
  echo "no suitable python3 (need: $want). Set PAL_PYTHON." >&2; exit 2
}
