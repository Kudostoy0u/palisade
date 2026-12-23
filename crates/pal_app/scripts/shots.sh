#!/bin/bash
# In-engine captures with one command, from the verified copy of the tree (see green.sh):
#   shots.sh world            twelve approaches to named places          shots.sh drop | combat | builds | rooms | menus | all
#   shots.sh town,fight      any names;  list them with:  shots.sh list          SEED=7 SIZE=1600x1000 OUT=shots/<crate>/polish/r01 shots.sh world
# Everything in one call runs in ONE process, so prefer one long list to many calls. One capture at a time: a second caller waits.
P="$(cd "$(dirname "$0")/../../.." && pwd)"; case "${1:-}" in "") sed -n 2,5p "$0"; exit 2 ;; -h|--help) sed -n 2,5p "$0"; exit 0 ;; esac
# One program at a time draws on this Mac: wait in the common queue of tools/gpu.sh.
[ -n "${PAL_SLOT:-}" ] || PAL_SLOT=1 exec "$P/tools/gpu.sh" "$P/crates/pal_app/scripts/shots.sh" "$@"
SPEC="$(IFS=,; echo "$*")"; OUT="${OUT:-$P/shots/pal_app}"; case "$OUT" in /*) ;; *) OUT="$P/$OUT" ;; esac
K="${TMPDIR:-/tmp}/palisade-shots.lock"; touch "$K/start"
[ "$SPEC" = list ] || mkdir -p "$OUT"
"$P/crates/pal_app/scripts/green.sh" run --headless-shot "$SPEC" --seed "${SEED:-7}" --size "${SIZE:-1600x1000}" --mute --out "$OUT" 2>&1 | grep -vE "^warning|^ *(\||=|-->|Compiling|Finished|Running)|^ *[0-9]* \||^$"
rc="${PIPESTATUS[0]}"
# Every new picture gets a line UNDER it (the picture itself is untouched): what it was built from and when.
[ "$SPEC" = list ] || find "$OUT" -maxdepth 1 -name '*.png' -newer "$K/start" -print0 | xargs -0 python3 "$P/crates/pal_app/scripts/stamp.py"
exit "$rc"
