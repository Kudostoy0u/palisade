#!/bin/bash
# Tests of every crate of the promoted copy, on the build box. --help
. "$(dirname "$0")/_py.sh"
py tools/crate_tests.py "$@"
