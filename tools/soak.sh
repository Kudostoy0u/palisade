#!/bin/bash
# Long autoplay matches: crashes, hangs, memory growth, frame spikes. --help
. "$(dirname "$0")/_py.sh"
py tools/soak.py "$@"
