#!/bin/bash
# Contact sheet of game captures; refuses stale or unstamped ones:  tools/sheet.sh out.png a.png b.png ... [--cols 4 --width 480 --visible pal_gear --preview]
NEED_IMG=1; . "$(dirname "$0")/_py.sh"
[ $# -ge 2 ] || { sed -n 2p "$0"; exit 2; }
py tools/image_diff.py --sheet "$@"
