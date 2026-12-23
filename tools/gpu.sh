#!/bin/bash
# Run one command while holding the machine-wide GPU slot; first come, first served:  tools/gpu.sh <command> [args]     (who has it: tools/status.sh)
# Everything that draws on this Mac goes through it: captures, benchmarks, soaks, renderer tests. Nested use is fine. Exit 5: waited 30 minutes in vain.
. "$(dirname "$0")/_py.sh"
case "${1:---help}" in -h|--help) false ;; esac || { sed -n 2,3p "$0"; exit 2; }
py tools/gpu.py "$@"
