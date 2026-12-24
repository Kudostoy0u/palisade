#!/bin/bash
# Runs ON THE BUILD BOX after a job (remote.sh starts it). Below 20 GB free it removes compiler output, folder `target`, of lanes without a job for 60 minutes, oldest first, until 43 GB (30 %) are free.
# Never sources, shots, bakes, caches, a lane with a job or a process in it, or the lanes of a promotion. Log: /work/tidy.log
LANES=${PAL_TEST_LANES:-/work/lanes}; LOW=${PAL_TEST_LOW:-20}; HIGH=${PAL_TEST_HIGH:-43}; LOG="$LANES/../tidy.log"; cd "$LANES" || exit 0
free() { df -k . | awk 'NR==2 {print int($4 / 1048576)}'; }; [ "$(free)" -lt "$LOW" ] || exit 0
exec 9> ../.tidy; flock -n 9 || exit 0
for l in *; do [[ "$l" =~ ^[A-Za-z0-9_-]+$ ]] && [ -d "$l/target/run" ] && [ ! -L "$l/target" ] || continue
  case "$l" in promo*|green*|mac_green*|production*) continue ;; esac; t=$(find "$l/target/run" -maxdepth 1 -type f -printf '%T@\n' | sort -n | tail -1); [ -z "$t" ] || echo "${t%.*} $l"; done | sort -n | while read -r t l; do
  [ "$(free)" -lt "$HIGH" ] || break; [ $(( $(date +%s) - t )) -ge 3600 ] || break
  flock -n "$l/.lock" bash -c '[ -z "$(find "$1/target/run" -maxdepth 1 -type f -mmin -60 | head -1)" ] || exit 0
    for c in /proc/[0-9]*/cwd; do case "$(readlink "$c" 2>/dev/null)/" in "$PWD/$1/"*) exit 0 ;; esac; done
    m=$(du -sm "$1/target" | cut -f1); nice -n 15 rm -rf "$PWD/$1/target"; mkdir -p "$1/target/run"; echo "$(date "+%d %b %T") $1 $m MB" >> ../tidy.log; echo "build box low on disk: cleared the compiler output of idle lane $1, $m MB" >&2' _ "$l"
done; exit 0
