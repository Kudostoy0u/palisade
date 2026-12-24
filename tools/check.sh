#!/bin/bash
# Fast gate: static checks, then build + test + clippy per crate, skipping crates that are unchanged since they last passed. --help
PAL_BOX=1; renice -n 15 $$ >/dev/null 2>&1      # its long work runs on the build box, so it goes on while the owner plays
. "$(dirname "$0")/_py.sh"
py tools/check.py "$@"
