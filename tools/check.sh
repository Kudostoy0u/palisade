#!/bin/bash
# Fast gate: static checks, then build + test + clippy per crate, skipping crates that are unchanged since they last passed. --help
. "$(dirname "$0")/_py.sh"
py tools/check.py "$@"
