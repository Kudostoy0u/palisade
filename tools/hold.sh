#!/bin/bash
# Let our jobs wait for one important run. --help
PAL_NO_WAIT=1; . "$(dirname "$0")/_py.sh"
py tools/hold.py "$@"
