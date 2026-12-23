#!/bin/bash
# Pictures for the art gate:  gate.sh <item> [more items]      item = pickaxe, AssaultRifle (or ar, pump, ...), glider, hud, datum, tidewright, kilnhand, weatherglass
# Every still exists twice: NAME.png at internal scale 0.67 and NAME_play.png at 0.48, the lowest a player sees (gfx.rs PLAY_SCALE); sheets sheet.png and sheet_play.png.
# Writes shots/gate/<item>/rNN_<sun|shade>_<1|3|15>m_<front|back>.png (2560x1664 plus a caption line), rNN_strip_00..11.png (run, stop, turn) and the sheets
# rNN_sheet.png, rNN_strip.png. Outfits also get rNN_jump_*, rNN_drift_* (under the glider) and grey thumbnails. hud gives rNN_snow, grass, interior, inventory, build.
# NN counts up by itself. Shows the verified copy: run green.sh update and green.sh bake first.
P="$(cd "$(dirname "$0")/../../.." && pwd)"; [ $# -gt 0 ] || { sed -n 2,5p "$0"; exit 2; }; rc=0
for I in "$@"; do
  D="$P/shots/gate/$I"; T="$D/.new_$$"; mkdir -p "$T"; n=$(ls "$D" | sed -nE 's/^r([0-9]+)_.*/\1/p' | sort -n | tail -1); R=$(printf 'r%02d' $((10#${n:-0} + 1)))
  OUT="$T" SIZE="${SIZE:-2560x1664}" "$P/crates/pal_app/scripts/shots.sh" "gate:$I" || rc=1
  python3 "$P/crates/pal_app/scripts/gate_sheet.py" "$T"
  for f in "$T"/*.png; do [ -e "$f" ] && mv "$f" "$D/${R}_$(basename "$f")"; done; rmdir "$T"; echo "$D/${R}_*: $(ls "$D" | grep -c "^${R}_") files"
done; exit $rc
