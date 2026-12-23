#!/bin/bash
# Play whole AI matches on the build box (no GPU there):  match_remote.sh [matches] [seed]   -> JSON summary, log lines of interest
# Timings printed here are for the build box, not for a Mac.
G="${PAL_GREEN:-$HOME/Library/Caches/Palisade-dev}/good"; cd "$G" && PAL_LANE="${PAL_LANE:-pal_app_match}" exec tools/remote.sh env PALISADE_HOME=shots/pal_app/match_home cargo run --release -p pal_app -- --headless --autoplay --start transport --seed "${2:-7}" --matches "${1:-1}" --exit-after "${LIMIT:-1500}" --mute
