#!/bin/bash
# Benchmark pal_app against the stored baseline, fail on >8% regression. --help
. "$(dirname "$0")/_py.sh"
py tools/bench.py "$@"
