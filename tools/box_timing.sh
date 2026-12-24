#!/bin/bash
# ON THE BUILD BOX, installed as /work/bin/timing.sh: run a speed test alone on processors that nobody else may use meanwhile.
#   from any copy of the tree:   PAL_LANE=<lane> tools/remote.sh bash /work/bin/timing.sh RUNS cargo test -p pal_world --test buildings island_totals_and_speed
# 1. Compiles first, among the others. 2. Takes 16 of the box's 64 processors away from every other program (a cpuset partition of the kernel); one timing job at a time.
# 3. Runs the command RUNS times, one after the other, one test at a time. All runs are in the log. Exit 0 when more than half of them passed: with 3 runs the middle one decides.
# A job with -p pal_qa counts as a long trial (tools/box_rank.sh) and waits behind the other long ones, unless its lane is ranked as promotion.
# Memory and the last cache level are still shared with the rest of the box, so the load is printed beside each run.
G=/sys/fs/cgroup/pal_timing
free() { sudo -n bash -c 'G=$1; [ -d $G ] || exit 0; echo member > $G/cpuset.cpus.partition; for p in $(cat $G/cgroup.procs); do echo $p > /sys/fs/cgroup/user.slice/cgroup.procs; done; rmdir $G' _ $G 2>/dev/null; }
if [ "${1:-}" = --watch ]; then while kill -0 "$2" 2>/dev/null; do sleep 2; done; flock -n /work/timing.lock true && free; exit 0; fi
N=${1:-}; shift; [[ "$N" =~ ^[1-9]$ ]] && [ $# -gt 0 ] || { sed -n 2,7p "$0"; exit 2; }
C=${PAL_TIMING_CPUS:-48-63}
if [ "${1:-} ${2:-}" = "cargo test" ]; then B=(); for a in "$@"; do [ "$a" != -- ] || break; B+=("$a"); done; "${B[@]}" --no-run || { echo "timing: does not compile, nothing was measured"; exit 1; }; fi
exec 6> /work/timing.lock; flock -n 6 || { echo "timing: another speed test is running, this one waits"; flock 6; }
free; trap free EXIT; trap 'exit 143' TERM INT HUP
sudo -n bash -c "echo +cpuset > /sys/fs/cgroup/cgroup.subtree_control; mkdir -p $G; echo $C > $G/cpuset.cpus; echo root > $G/cpuset.cpus.partition" 2>/dev/null
P=$(cat $G/cpuset.cpus.partition 2>/dev/null); [ "$P" = root ] || { echo "timing: could not reserve processors ($P), nothing was measured"; exit 2; }
setsid bash "$0" --watch $$ > /dev/null 2>&1 < /dev/null 6>&- 7>&- 8>&- &      # if this script is killed outright, the processors still go back
ok=0; S=
for i in $(seq "$N"); do
  o=$(mktemp); t=$(date +%s.%N); bash -c 'sudo -n sh -c "echo $$ > '$G'/cgroup.procs" || exit 97; export RUST_TEST_THREADS=1 RAYON_NUM_THREADS=16; exec "$@"' _ "$@" > "$o" 2>&1 6>&-; r=$?
  e=$(awk -v a="$t" -v b="$(date +%s.%N)" 'BEGIN { printf "%.1f", b - a }'); cat "$o"; n=$(grep -oE '[0-9]+(\.[0-9]+)? ?ms' "$o" | head -6 | tr '\n' ' '); rm -f "$o"
  if ! [ "$r" = 97 ]; then :; else echo "timing: the run could not be moved to its own processors"; exit 2; fi
  [ $r = 0 ] && ok=$((ok + 1)); S="$S"$'\n'"timing: run $i of $N $([ $r = 0 ] && echo passed || echo "FAILED (exit $r)") in $e s, processors $C alone, box load $(cut -d' ' -f1 /proc/loadavg)${n:+, times in its output: $n}"
done
echo "$S"; [ $((ok * 2)) -gt "$N" ] && { echo "timing: $ok of $N passed: PASS"; exit 0; }; echo "timing: $ok of $N passed: FAIL"; exit 1
