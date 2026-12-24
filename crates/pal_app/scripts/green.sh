#!/bin/bash
# Keep a verified copy of the whole workspace, so integration work never trips over a crate that is being edited.
#   green.sh update [tries]      copy the live tree; ON THE BUILD BOX type-check for macOS, pal_app's tests, the whole island (missing names) and beside them the tests
#                                of every crate; the draw check on this Mac. Only if ALL of it passes is the copy promoted and stamped.
#                                PAL_PIN=<dir>  takes the crates in <dir>/crates instead of the live ones; PAL_KEEP="pal_a pal_b"  leaves these at the last verified version
#                                PAL_BEFORE_DRAWS=<command>  runs before the one step that needs this Mac, e.g. to wait for a measurement
#                                PAL_PROMO=<number>  of this promotion, so that qa/known_red.txt counts; PAL_QA=1  also waits for QA's line in qa_word.txt
#   green.sh retry               the same checks on next/ as it is, after PAL_PIN / PAL_KEEP; the live tree is not read (a frozen copy with one red crate)
#   green.sh mine                only pal_app comes from the live tree; every other crate stays at its last verified version. Tests: pal_app; the stamp says so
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
verify() { export PAL_LANE="green_app_$(printf %s "$PWD" | shasum | cut -c1-6)"; crates/pal_app/scripts/check_remote.sh && echo "== ignored pal_app" && tools/remote.sh cargo test -p pal_app && tools/remote.sh cargo test -p pal_app --lib -- --ignored winner_is_seen_in_a_hundred_places item_icons && names && ${PAL_BEFORE_DRAWS:-true} && mactests; }
# The tests of pal_render need Metal: compiled on the box, run here.
mactests() { local t; echo "== mac pal_render src/lib.rs"; PAL_LANE= tools/mac.sh run -p pal_render --lib || return 1; for t in draws ui_shader; do [ -f "crates/pal_render/tests/$t.rs" ] || continue; echo "== mac pal_render tests/$t.rs"; PAL_LANE= tools/mac.sh run -p pal_render --test $t || return 1; done; }
# Tests of every crate in a checkout of their own beside `verify`, judged against qa/known_red.txt: see gate_tests.py. 0 = pass, 1 = red, 2 = could not run.
tests() { PAL_GREEN="$G" python3 "$LIVE/crates/pal_app/scripts/gate_tests.py" "$PWD"; }
# PAL_QA=1: QA runs the slow tests on next/ at the same time and writes $G/qa_word.txt for exactly this source ($G/next.source); format: gate_tests.py. No stamp without it.
word() { local n rc; for n in $(seq 1 720); do rc=0; WORD="$(python3 "$LIVE/crates/pal_app/scripts/gate_tests.py" --qa "$(cat "$G/next.source")" "$G/qa_word.txt" "$G/tests.raw" "$G/check.log")" || rc=$?; [ $rc = 3 ] || { echo "$WORD"; return $rc; }; sleep 10; done; echo "no word from QA in two hours"; return 1; }
# PAL_PIN and PAL_KEEP replace crates in next/ and leave their names in PINNED for the stamp.
PINNED=; pins() { local c; [ -z "${PAL_PIN:-}" ] || for c in "$PAL_PIN"/crates/*/; do rsync -rlpc --delete "$c" "$G/next/crates/$(basename "$c")/"; PINNED="$PINNED $(basename "$c") (from $PAL_PIN)"; done
  for c in ${PAL_KEEP:-}; do [ -d "$G/good/crates/$c" ] || { echo "PAL_KEEP: no $c in the verified copy"; exit 2; }; rsync -rlpc --delete "$G/good/crates/$c/" "$G/next/crates/$c/"; PINNED="$PINNED $c (last verified)"; done; [ -z "$PINNED" ] || echo "pinned:$PINNED"; }
# release.sh runs the ignored tests outside QA's list beside the gate; the count waits for them (at most 20 minutes) and reads their log.
extra() { local i; [ -d "$G/release" ] && [ -f "$G/release/gate.txt" ] && ! grep -q "^end" "$G/release/gate.txt" || return 0; for i in $(seq 1 240); do grep -q "^end" "$G/release/slow.txt" 2>/dev/null && break; sleep 5; done; [ ! -f "$G/extra.raw" ] || printf %s "$G/extra.raw"; }
WHY='could not compile|FAILED|panicked|not running|MISSING NAMES|still starting|no build came back|No space left'
# Both halves run to their end, so that one pass shows everything that is red. Nothing is copied to good/ and nothing stamped before both have passed.
gate() { local L="$G/check.log" T="$G/tests.log" a b p
  python3 "$LIVE/crates/pal_app/scripts/stamp.py" --hash "$G/next" > "$G/next.source"; echo "source $(cat "$G/next.source")"
  rm -f "$G/tests.raw"; (cd "$G/next" && tests) > "$T" 2>&1 & p=$!; (cd "$G/next" && verify) > "$L" 2>&1; a=$?; echo "types, pal_app, island, draws: $([ $a = 0 ] && echo pass || echo RED) $(date +%T)"; wait $p; b=$?
  echo "tests of all crates: $([ $b = 0 ] && echo pass || echo RED) $(date +%T)  $(tail -1 "$T")"
  if [ $a = 0 ] && [ $b = 0 ]; then WORD=; [ -z "${PAL_QA:-}" ] || { echo "waiting for QA's word in $G/qa_word.txt"; word || b=4; }; fi
  COUNT="$(python3 "$LIVE/crates/pal_app/scripts/gate_tests.py" --count "$G/next" "$(cat "$G/next.source")" "$G/qa_word.txt" "$G/tests.raw" "$L" $(extra) 2>&1)" || { [ $a$b != 00 ] || b=3; }; echo "$COUNT"
  [ $a = 0 ] && [ $b = 0 ] && return 0
  echo "NOT green ($(date +%T)), nothing promoted:"; [ $a = 0 ] || grep -m5 -E "$WHY" "$L" | cut -c1-200; [ $b = 0 ] || tail -12 "$T" | cut -c1-200; return 1; }
# PAL_BEFORE_STAMP=<program>: a condition from outside the tests (an answer somebody owes). It waits until the answer is there; anything but exit 0 stamps nothing.
promote() { [ -z "${PAL_BEFORE_STAMP:-}" ] || "$PAL_BEFORE_STAMP" || { echo "NOT stamped: the condition before the stamp is not met"; exit 1; }; copy "$G/next" "$G/good"; python3 "$LIVE/crates/pal_app/scripts/stamp.py" --source "$G/good" "$@"; cat "$G/good/STAMP"; }
ALL="tested: types for macOS, tests of every crate, whole island without missing names, draw check"
# Generate the whole island once on the box, without the cache. A mesh the island asks for and nobody made is only one line on stderr, and the place stays empty in the
# game (the bare fields of promotion 2). The files stay on the box. Names missing on purpose go into names_allowed.txt, one per line, with their owner behind them.
names() { local L; L="$(mktemp)"; PAL_BACK_ONLY=none tools/remote.sh env PALISADE_HOME=shots/pal_app/home cargo run --release -p pal_app -- --bake --no-cache --mute > "$L" 2>&1; local rc=$?; cat "$L"; python3 crates/pal_app/scripts/names.py "$L" $rc; }
lock() { K="$G/lock"; mkdir -p "$G"; until mkdir "$K" 2>/dev/null; do o=$(cat "$K/pid" 2>/dev/null); [ -n "$o" ] && ! kill -0 "$o" 2>/dev/null && { rm -rf "$K"; continue; }; sleep 3; done; echo $$ > "$K/pid"; trap 'rm -rf "$K"' EXIT; }
case "${1:-}" in
update)
  lock
  for i in $(seq 1 "${2:-1}"); do
    PINNED=; rm -f "$G/qa_word.txt"; copy "$LIVE" "$G/next"; echo "copied: $(date +%T)"; pins
    if gate; then promote "$ALL" "$(tail -1 "$G/tests.log")" "$COUNT" "${WORD:-QA ran nothing extra on this copy}" ${PINNED:+"pinned:$PINNED"}; echo "green: $(date +%T)"; exit 0; fi; [ "$i" = "${2:-1}" ] || sleep 60
  done; exit 1 ;;
retry) lock; rm -f "$G/qa_word.txt"; pins; if gate; then promote "$ALL" "$(tail -1 "$G/tests.log")" "$COUNT" "${WORD:-QA ran nothing extra on this copy}" ${PINNED:+"pinned:$PINNED"}; echo "green: $(date +%T)"; else exit 1; fi ;;
# The gate on next/ was cut off from outside; its big parts had passed on exactly this source: the clock tests and the draw check run now, then QA's word and the stamp.
resume)
  lock; pins; S="$(python3 "$LIVE/crates/pal_app/scripts/stamp.py" --hash "$G/next")"; L="$G/check.log"
  [ "$S" = "$(cat "$G/next.source")" ] || { echo "next/ is $S, the gate ran on $(cat "$G/next.source"): run retry"; exit 1; }
  grep -q "^names: every mesh" "$L" && [ "$L" -nt "$G/next.source" ] || { echo "types, pal_app and names have not passed: run retry"; exit 1; }
  sed -i '' '/Terminated: 15/d' "$L"; echo "source $S, going on after the cut $(date +%T)"
  { [ ! "$G/clock.raw" -nt "$G/tests.log" ] && [ "$G/clock.raw" -nt "$G/tests.raw" ] && [ "$G/tests.raw" -nt "$G/next.source" ] && tail -1 "$G/tests.log" | grep -q " crates (.*), 0 red;" || (cd "$G/next" && PAL_GREEN="$G" python3 "$LIVE/crates/pal_app/scripts/gate_tests.py" --rest "$PWD") > "$G/tests.log" 2>&1; } & p=$!   # a finished green run on this source is not repeated
  (export PAL_LANE="green_app_$(printf %s "$G/next" | shasum | cut -c1-6)"; cd "$G/next" && ${PAL_BEFORE_DRAWS:-true} && mactests) >> "$L" 2>&1; a=$?; echo "draws: $([ $a = 0 ] && echo pass || echo RED) $(date +%T)"
  wait $p; b=$?; T="$(tail -1 "$G/tests.log")"; echo "crate tests: $([ $b = 0 ] && echo pass || echo RED) $(date +%T)  $T"
  [ $a = 0 ] && [ $b = 0 ] || { grep -m5 -E "$WHY" "$L" | cut -c1-200; tail -5 "$L" | cut -c1-200; exit 1; }
  WORD=; if [ -n "${PAL_QA:-}" ]; then echo "waiting for QA's word"; word || exit 1; fi
  COUNT="$(python3 "$LIVE/crates/pal_app/scripts/gate_tests.py" --count "$G/next" "$S" "$G/qa_word.txt" "$G/tests.raw" "$L" $(extra) 2>&1)" || { echo "$COUNT"; exit 1; }; echo "$COUNT"
  promote "$ALL" "$T" "$COUNT" "${WORD:-QA ran nothing extra on this copy}" ${PINNED:+"pinned:$PINNED"}; echo "green: $(date +%T)" ;;
mine)
  lock; was="$(sed -n 1p "$G/good/STAMP" 2>/dev/null)"
  copy "$G/good" "$G/next"; rsync -rlpc --delete "$LIVE/crates/pal_app/" "$G/next/crates/pal_app/"; L="$G/check.log"
  if (cd "$G/next" && verify) > "$L" 2>&1; then promote "tested now: pal_app only (types, its tests, whole island, draw check). NOT run again: every other crate, unchanged since: ${was:-unknown}"; echo "green (pal_app only): $(date +%T)"
  else grep -A9 "^error" "$L" | head -100; grep -E "FAILED|panicked" "$L"; exit 1; fi ;;
bake) shift; cd "$G/good" && exec crates/pal_app/scripts/bake.sh "$@" ;;
run) shift; cd "$G/good" && export PALISADE_HOME="${PAL_RUN_HOME:-$G/good/shots/pal_app/home}" PAL_LANE="mac_$PROF" && exec tools/mac.sh run -p pal_app -- "$@" ;;   # compiled on the box, linked and run here
# The candidate copy, before it is promoted: its cache starts as a clone of the good one, then only what changed is generated on the box.
bake-next) shift; mkdir -p "$G/next/shots/pal_app/home/cache"; for f in "$G/good/shots/pal_app/home/cache/"*; do t="$G/next/shots/pal_app/home/cache/$(basename "$f")"; [ -e "$t" ] || cp -cR "$f" "$t"; done; cd "$G/next" && exec crates/pal_app/scripts/bake.sh "$@" ;;
run-next) shift; cd "$G/next" && export PALISADE_HOME="${PAL_RUN_HOME:-$G/next/shots/pal_app/home}" PAL_LANE="mac_${PROF}_next" && exec tools/mac.sh run -p pal_app -- "$@" ;;
*) sed -n 2,16p "$0"; exit 2 ;;
esac
