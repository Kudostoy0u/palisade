# ON THE BUILD BOX, installed as /work/bin/rank.sh. Sourced by the shell of every job in /work/lanes, before the job: by remote.sh, and through ~/.profile for older copies of it.
# It decides who gets the processors when there are more jobs than processors, by kernel groups (cgroups), so that it holds for rustc and test programs too:
#   promo   lanes promo*, green*, mac_green*, and those in /work/promolanes (lane, from when: epoch)   before everything else, up to 48 processors
#           on the box for releases (/work/releasebox, written by `remote.sh release`) also qa*; its guests, the merge gates, come behind them as builds
#   gate    tools/check.sh --crate X of the live tree (lane pal_x, cargo -p pal_x --message-format json), until the time in /work/gatefirst: level with promo, up to 16; later a build
#   build   compiling, checks, ordinary tests      up to 16
#   long    trials and bakes (LONG below)          behind the builds, up to 16, at most 4 at once (/work/places), none may start between the two times in /work/nolong
#           lanes in /work/firstlong (one per line, Production's word) start at once, also in that time; they stay long: 16 processors, behind everything else
# Nothing here may ever stop a job: every step that fails is skipped. Log: /work/rank.log
LONG='(^|[^a-z_])(robust|bots|gun_search|walk_exam|soak)([^a-z_]|$)|--bin arsenal|--bake|example bake|pal_bake|-p pal_qa|fuzz'
pal_class() { case "$1" in promo*|green*|mac_green*) echo promo; return ;; qa*) [ ! -e /work/releasebox ] || { echo promo; return; } ;; esac
  [ -z "$(awk -v l="$1" -v t="$(date +%s)" '$1 == l && t >= $2' /work/promolanes 2>/dev/null)" ] || { echo promo; return; }
  case "$2" in "cargo "*" -p $1 --message-format json"*) [ "$(date +%s)" -ge "$(cat /work/gatefirst 2>/dev/null || echo 0)" ] || { echo gate; return; } ;; esac
  case "$2" in "cargo check"*|"cargo clippy"*|"cargo build"*|*"--target aarch64-apple-darwin"*) echo build; return ;; esac; if [[ "$2" =~ $LONG ]]; then echo long; else echo build; fi; }
pal_group() { local c=1600000 w=500; case "$1" in promo) c=4800000; w=10000 ;; gate) w=10000 ;; long) w=50 ;; esac      # class, lane, process ids...
  sudo -n bash -c 'R=/sys/fs/cgroup/pal; k=$1; l=$2; c=$3; w=$4; shift 4; mkdir -p $R/$k/$l; for g in /sys/fs/cgroup $R $R/$k; do echo +cpu > $g/cgroup.subtree_control; done
    echo 1000 > $R/cpu.weight; echo $w > $R/$k/cpu.weight; echo "$c 100000" > $R/$k/$l/cpu.max; for p in "$@"; do echo $p > $R/$k/$l/cgroup.procs; done' _ "$1" "$2" "$c" "$w" "${@:3}" 2>/dev/null || true; }
pal_place() { local t0 now a b i n; t0=$(date +%s); n=$(cat /work/places 2>/dev/null || echo 4); exec 7> /work/long.gate; flock 7      # first come, first served
  while :; do now=$(date +%s); a=0; b=0; { read -r a b < /work/nolong; } 2>/dev/null || true
    if [ "$now" -lt "${a:-0}" ] || [ "$now" -ge "${b:-0}" ]; then for i in $(seq 1 "$n"); do exec 8> "/work/long.$i"; flock -n 8 && break 2; done; exec 8>&-; fi
    [ -n "${told:-}" ] || { echo "build box: long trials and bakes take turns, $n at once$([ "$now" -ge "${a:-0}" ] && [ "$now" -lt "${b:-0}" ] && echo ", none before $(TZ=America/Chicago date -d "@$b" +%H:%M)"); this one waits" >&2; told=1; }; sleep 3; done
  exec 7>&-; echo $(( $(date +%s) - t0 )); }
pal_rank() { local l c k w=0; l=${PWD#"${PAL_LANES:-/work/lanes}"/}; l=${l%%/*}; [[ "$l" =~ ^[A-Za-z0-9_-]+$ ]] || return 0; c=$1; c=${c##*CARGO_TERM_COLOR=never; }; k=$(pal_class "$l" "$c")
  export PAL_RANKED=$k RUST_TEST_THREADS=${RUST_TEST_THREADS:-$([ "$k" = promo ] && echo 48 || echo 16)}
  if [ "$k" = long ] && ! grep -qx "$l" /work/firstlong 2>/dev/null; then local t0; t0=$(date +%s); pal_place > /dev/null; w=$(( $(date +%s) - t0 )); fi
  pal_group "$k" "$l" $$; echo "$(date +%s) $k $l $w ${c:0:90}" >> /work/rank.log 2>/dev/null || true; }
[ -n "${PAL_RANKED:-}" ] || pal_rank "${PAL_CMD:-${BASH_EXECUTION_STRING:-}}" || true
