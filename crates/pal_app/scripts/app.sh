#!/bin/bash
# The game as one app that needs nothing else: tools/bundle.sh, plus everything baked inside it (Contents/Resources/content).
#   app.sh make <promoted tree>     builds dist/new/PALISADE.app from that tree's own program and its baked files
#   app.sh prove [script.pal]       plays dist/new/PALISADE.app without a window, with an empty home, and with the workspace, the caches and the scratch
#                                   folder locked away from it by the system: whatever it still loads comes out of the app
#   app.sh accept                   puts it at dist/PALISADE.app; the one before stays as dist/PALISADE-previous.app
# Nothing here compiles. `make` stops when a baked file is missing: such an app would show plain textures or build for minutes at its first start.
set -euo pipefail
P="$(cd "$(dirname "$0")/../../.." && pwd)"; N="$P/dist/new/PALISADE.app"; T="${PAL_APP_PROOF:-${TMPDIR:-/tmp}/palisade_proof}"
case "${1:-}" in
make)
  G="$(cd "$2" && pwd)"; H="$G/shots/pal_app/home/cache"; [ "$(df -g "$P" | awk 'NR==2 {print $4}')" -ge 8 ] || { echo "under 8 GB free: stopping" >&2; exit 3; }
  (cd "$G" && tools/bundle.sh --no-build); mkdir -p "$P/dist/new"; [ ! -d "$N" ] || rm -r "$P/dist/new/PALISADE.app"; mv "$G/dist/PALISADE.app" "$N"
  C="$N/Contents/Resources/content"; mkdir "$C"; missing=0; "$N/Contents/MacOS/PALISADE" --content-list > "$P/dist/new/content.txt"
  while IFS= read -r f; do if [ -e "$H/$f" ]; then cp -cR "$H/$f" "$C/"; else echo "MISSING $f"; missing=1; fi; done < "$P/dist/new/content.txt"
  [ $missing = 0 ] || { echo "not complete: the app is not ready" >&2; exit 1; }
  cp "$G/crates/pal_app/scripts/how_to_play.txt" "$P/dist/new/HOW TO PLAY.txt"      # of the copy, not of the live tree: it describes this app
  codesign --force --sign - "$N" 2>/dev/null; codesign --verify --strict "$N"
  echo "$N $(du -sh "$N" | cut -f1), $(wc -l < "$P/dist/new/content.txt" | tr -d ' ') baked files, $(grep -c '^hero_' "$P/dist/new/content.txt") packs; from $(head -1 "$G/STAMP" 2>/dev/null || echo "$G, not promoted yet, source $(cat "$G/../next.source" 2>/dev/null)")" ;;
prove)
  mkdir -p "$T"; R="$(mktemp -d "$T/run.XXXXXX")"; R="$(cd "$R" && pwd -P)"; mkdir "$R/home" "$R/out"; cp -cR "$N" "$R/PALISADE.app"; S="${2:-$P/crates/pal_app/scripts/fullmatch.pal}"; cp "$S" "$R/play.pal"
  cat > "$R/lock.sb" <<B
(version 1)(allow default)
(deny file-read* file-write* (subpath "$(cd "$P" && pwd -P)") (subpath "$HOME/Library/Caches/Palisade") (subpath "$HOME/Library/Caches/Palisade-dev") (subpath "$HOME/Library/Application Support/Palisade") (subpath "$HOME/Library/Application Support/PALISADE"))
B
  rc=0; (cd "$R" && PALISADE_HOME="$R/home" "$P/tools/gpu.sh" sandbox-exec -f "$R/lock.sb" "$R/PALISADE.app/Contents/MacOS/PALISADE" --headless --verbose --script "$R/play.pal" --out "$R/out" --mute ${PAL_APP_ARGS:-}) > "$R/log.txt" 2>&1 || rc=$?
  rm -r "$R/PALISADE.app"
  n=$(grep -c '^hero_' "$P/dist/new/content.txt"); echo "run rc=$rc, log $R/log.txt"; grep -E "hero sets|all content ready" "$R/log.txt" || true
  bad=$(grep -E "UNREADABLE|no baked|do not fit| built [0-9]|cannot cache|panicked" "$R/log.txt" || true); [ -z "$bad" ] || { echo "$bad"; rc=1; }
  grep -q "$n hero sets" "$R/log.txt" || { echo "RED: not $n packs loaded"; rc=1; }; exit $rc ;;
accept) [ -d "$N" ]; if [ -d "$P/dist/PALISADE.app" ]; then [ ! -d "$P/dist/PALISADE-previous.app" ] || rm -r "$P/dist/PALISADE-previous.app"; mv "$P/dist/PALISADE.app" "$P/dist/PALISADE-previous.app"; fi; mv "$N" "$P/dist/PALISADE.app"; mv "$P/dist/new/HOW TO PLAY.txt" "$P/dist/HOW TO PLAY.txt"; echo "$P/dist/PALISADE.app" ;;
*) sed -n 2,8p "$0"; exit 2 ;;
esac
