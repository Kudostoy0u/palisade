#!/bin/bash
# One-screen studio status. Runs no compiler. --help
. "$(dirname "$0")/_py.sh"
py tools/status.py "$@"
