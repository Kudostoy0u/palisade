#!/bin/bash
# Exercise both a same-session replay and a second cold launch against a private library.
set -euo pipefail
cd "$(dirname "$0")/.."
app="${1:-dist/PALISADE Build 18.app/Contents/MacOS/PALISADE}"
work=$(mktemp -d)
echo "Replay smoke test in $work"
export PALISADE_HOME="$work"
PALISADE_RECORD=1 "$app" --script crates/pal_app/scripts/replay18.pal --seed 7 --size 1280x720 --out "$work" --mute
cat > "$work/play.pal" <<'PAL'
reel library; reel watch; expect seed=7
mark; wait 1; expect moved>0.1; reel camera; reel hide
film pov 0.3; wait 0.3; reel forward; wait 1; reel exit; quit
PAL
"$app" --film --script "$work/play.pal" --seed 432 --size 1280x720 --out "$work" --mute
for shot in live library follow eyes orbit pov_0000 pov_0017; do
    test -s "$work/$shot.png"
done
test "$(find "$work/support/Replays/18" -name '*.local' -type f | wc -l | tr -d ' ')" = 1
