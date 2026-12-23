#!/bin/bash
# Picture check before a green copy is promoted. --help
NEED_IMG=1; . "$(dirname "$0")/_py.sh"
py tools/picture.py "$@"
