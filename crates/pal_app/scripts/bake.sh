#!/bin/bash
# Generate every cached asset (meshes, materials, island, item icons, hero packs) on the build box and bring home what this Mac does not have yet.
# Development runs then use the same folder:  PALISADE_HOME="$PWD/shots/pal_app/home" tools/mac.sh run -p pal_app -- ...
#   crates/pal_app/scripts/bake.sh [--world-seed n]        NO_HERO=1 leaves the hero packs out (their owner is still changing them)
cd "$(dirname "$0")/../../.."
# One checkout on the box per copy of the tree: with a shared one, a check of the live tree swapped the sources under a running bake.
export PAL_LANE="${PAL_LANE:-pal_app_$(printf %s "$PWD" | shasum | cut -c1-6)}"
C=shots/pal_app/home/cache; mkdir -p $C
# The line home is slow (about 1.7 MB/s for everybody) and a full cache is 600 MB. File names carry the key of their content, so whatever another copy of the
# tree on this Mac already has is cloned (no space, no time) and the box sends the rest. items_cells.bin has no key: it always comes when it changed.
for s in "$HOME"/Library/Caches/Palisade-dev*/good/$C; do [ "$s" -ef $C ] && continue; [ -d "$s" ] || continue
  for f in "$s"/*; do b="$(basename "$f")"; [ "$b" = items_cells.bin ] && [ -e "$C/$b" ] && continue
    if [ -d "$f" ]; then for g in "$f"/*; do [ -e "$g" ] && [ ! -e "$C/$b/$(basename "$g")" ] && mkdir -p "$C/$b" && cp -c "$g" "$C/$b/"; done
    elif [ -e "$f" ] && [ ! -e "$C/$b" ]; then cp -c "$f" "$C/$b"; fi; done; done
HAVE=" $(cd $C && find . -type f ! -name '.*' ! -name items_cells.bin | sed 's|^\./||' | tr '\n' ' ')"
# Second half: hero packs (meshes with their own baked textures) that the game reports missing, straight into the same cache.
# `back` decides by file time what remote.sh carries home: files this Mac has become old, files it lacks become new.
exec tools/remote.sh --back "$C" env HAVE="$HAVE" NO_HERO="${NO_HERO:-}" bash -c 'set -o pipefail; H=shots/pal_app/home; mkdir -p target
back() { rm -rf shots/hero/*.png; (cd $H/cache && find . -type f | sed "s|^\./||" | while read -r f; do [ "$f" = items_cells.bin ] && continue; case "$HAVE" in *" $f "*) touch -d "2 days ago" "$f" ;; *) touch "$f" ;; esac; done); }; trap back EXIT
PALISADE_HOME=$H cargo run --release -p pal_app -- --bake --mute "$@" | tee target/bake.out || exit 1
A=$(sed -n "s/^hero missing //p" target/bake.out | tr "\n" " "); [ -n "$A" ] && [ -z "$NO_HERO" ] || exit 0
# A new box misses packs that this Mac has. The list of the finished program names every file with its key: only what neither of the two has is made.
A=$(PALISADE_HOME=$H cargo run -q --release -p pal_app -- --content-list | grep "^hero_" | while read -r f; do [ -e "$H/cache/$f" ] || case "$HAVE" in *" $f "*) ;; *) echo "$f" ;; esac; done | sed -E "s/^hero_(.*)_[0-9a-f]+(\..*)?$/\1/" | sort -u | tr "\n" " "); [ -n "$A" ] || { echo "all packs are on the Mac"; exit 0; }
cargo run --release -p pal_bake --features character,gear,cloth --example bake -- $A || exit 1
for f in shots/hero/hero_*_*.bin; do [ -e "$f" ] && mv "$f" $H/cache/; done; exit 0' bake "$@"
