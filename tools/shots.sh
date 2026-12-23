#!/bin/bash
# Golden-image visual regression. --help
. "$(dirname "$0")/_py.sh"
NEED_IMG=1; py tools/shots.py "$@"
