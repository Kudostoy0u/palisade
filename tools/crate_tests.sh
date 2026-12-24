#!/bin/bash
# Tests of every crate of the promoted copy, on the build box. --help
PAL_BOX=1; renice -n 15 $$ >/dev/null 2>&1      # its long work runs on the build box, so it goes on while the owner plays
. "$(dirname "$0")/_py.sh"
py tools/crate_tests.py "$@"
