#!/bin/bash
# Keep a verified copy of the whole workspace, so integration work never trips over a crate that is being edited.
#   green.sh update [tries]      copy the live tree, type-check for macOS and run pal_app's tests ON THE BUILD BOX, promote the copy if both pass
#                                PAL_PIN=<dir>  takes the crates in <dir>/crates instead of the live ones
#   green.sh mine                the same, but only pal_app comes from the live tree; every other crate stays at its last verified version
#   green.sh bake [args]         generate the asset cache for the verified copy on the build box
#   green.sh run <args>          run the verified copy here (compiled on the box by tools/mac.sh), using the baked cache
#   green.sh bake-next | run-next <args>   the same two for the candidate copy (next/), before promotion; own checkout on the box
# The copy lives in $PAL_GREEN (default ~/Library/Caches/Palisade-dev). Bake and run use identical sources, hence identical cache keys.
set -uo pipefail
LIVE="$(cd "$(dirname "$0")/../../.." && pwd)"; G="${PAL_GREEN:-$HOME/Library/Caches/Palisade-dev}"
# One profile folder per copy: two copies sharing one would mix their artefacts.
PROF=green; [ "$G" = "$HOME/Library/Caches/Palisade-dev" ] || PROF="green_$(basename "$G" | tr -c "a-zA-Z0-9\n" _)"
# Compare by content and do NOT keep file times: with the old times Cargo thinks a corrected file is older than its last build and keeps the stale binary (that hid the APP-001 fix).
copy() { mkdir -p "$2"; rsync -rlpc --delete --exclude /target --exclude /shots --exclude /dist --exclude /.git "$1/" "$2/"; }
# Run inside a copy: types for macOS and pal_app's tests on the box, then the real shaders on this Mac's GPU (built on the box). Shaders are text until
# the game starts, so only the last step sees a broken one.
verify() { export PAL_LANE="pal_app_$(printf %s "$PWD" | shasum | cut -c1-6)"; crates/pal_app/scripts/check_remote.sh && tools/remote.sh cargo test -p pal_app && PAL_LANE= tools/mac.sh run -p pal_render --test draws; }
lock() { K="$G/lock"; mkdir -p "$G"; until mkdir "$K" 2>/dev/null; do o=$(cat "$K/pid" 2>/dev/null); [ -n "$o" ] && ! kill -0 "$o" 2>/dev/null && { rm -rf "$K"; continue; }; sleep 3; done; echo $$ > "$K/pid"; trap 'rm -rf "$K"' EXIT; }
case "${1:-}" in
update)
  lock
  for i in $(seq 1 "${2:-1}"); do
    copy "$LIVE" "$G/next"; L="$G/check.log"
    # PAL_PIN=<dir>: crates in <dir>/crates replace the live ones, for a team that is in the middle of an edit and named its last good version.
    [ -z "${PAL_PIN:-}" ] || for c in "$PAL_PIN"/crates/*/; do rsync -rlpc --delete "$c" "$G/next/crates/$(basename "$c")/"; echo "pinned: $(basename "$c")"; done
    if (cd "$G/next" && verify) > "$L" 2>&1; then copy "$G/next" "$G/good"; python3 "$LIVE/crates/pal_app/scripts/stamp.py" --source "$G/good"; echo "green: $(date +%T)"; exit 0; fi
    echo "not green ($(date +%T)): $(grep -m3 -E 'could not compile|FAILED|panicked|not running|still starting|no build came back' "$L" | tr '\n' ' ')"; [ "$i" = "${2:-1}" ] || sleep 60
  done; exit 1 ;;
mine)
  lock
  copy "$G/good" "$G/next"; rsync -rlpc --delete "$LIVE/crates/pal_app/" "$G/next/crates/pal_app/"; L="$G/check.log"
  if (cd "$G/next" && verify) > "$L" 2>&1; then copy "$G/next" "$G/good"; python3 "$LIVE/crates/pal_app/scripts/stamp.py" --source "$G/good"; echo "green (pal_app only): $(date +%T)"; else grep -A9 "^error" "$L" | head -100; grep -E "FAILED|panicked" "$L"; exit 1; fi ;;
bake) shift; cd "$G/good" && exec crates/pal_app/scripts/bake.sh "$@" ;;
run) shift; cd "$G/good" && export PALISADE_HOME="${PAL_RUN_HOME:-$G/good/shots/pal_app/home}" PAL_LANE="mac_$PROF" && exec tools/mac.sh run -p pal_app -- "$@" ;;   # compiled on the box, linked and run here
# The candidate copy, before it is promoted: its cache starts as a clone of the good one, then only what changed is generated on the box.
bake-next) shift; mkdir -p "$G/next/shots/pal_app/home/cache"; for f in "$G/good/shots/pal_app/home/cache/"*; do t="$G/next/shots/pal_app/home/cache/$(basename "$f")"; [ -e "$t" ] || cp -cR "$f" "$t"; done; cd "$G/next" && exec crates/pal_app/scripts/bake.sh "$@" ;;
run-next) shift; cd "$G/next" && export PALISADE_HOME="${PAL_RUN_HOME:-$G/next/shots/pal_app/home}" PAL_LANE="mac_${PROF}_next" && exec tools/mac.sh run -p pal_app -- "$@" ;;
*) sed -n 2,11p "$0"; exit 2 ;;
esac
