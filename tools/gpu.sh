#!/bin/bash
# Run one command while holding the machine-wide GPU slot; first come, first served:  tools/gpu.sh <command> [args]     (who has it: tools/gpu.sh --status)
# Everything that draws on this Mac goes through it: captures, benchmarks, soaks, renderer tests. Nested use is fine. Exit 5: waited 30 minutes in vain, 6: your team already has a job waiting.
# Order: PAL_GPU=measure (only with the Director's word), promotion, look, film (PAL_GPU=film, or film/clip in a file name), benchmarks. PAL_TEAM=name if no folder tells who you are.
# Everything in it starts with nice 15 and RAYON_NUM_THREADS=3 (set the number yourself if a run needs another one), except PAL_GPU=measure. One line tells when the game finds no cache.
# It refuses to open the game window on the owner's screen (exit 2) unless the Director has permitted that one run: docs/ENGINEERING.md, "The owner's screen".
# With a rented Mac, finished programs run there when it is free and only their pictures come back; PAL_HERE=1 keeps a job on this Mac. Measurements, benchmarks, promotions and scripts always stay here.
# A relative program path counts from the folder you call from. It starts in the workspace root, so give files in its arguments as absolute paths.
if [ -f "$(dirname "$0")/_loose.sh" ]; then . "$(dirname "$0")/_loose.sh"; fi
case "${1:-}" in /*|-*|"") ;; */*) [ ! -f "$PWD/$1" ] || { x="$PWD/$1"; shift; set -- "$x" "$@"; } ;; esac
# With a rented Mac (tools/farmac.py) a job may go on while the owner plays: it runs there, or gpu.py lets it wait until he has stopped.
[ ! -s "$HOME/.palisade/mac" ] || PAL_BOX=1
. "$(dirname "$0")/_py.sh"
if [ "${1:-}" = --status ]; then py tools/status.py --gpu; fi
case "${1:---help}" in -*) false ;; esac || { sed -n 2,8p "$0"; exit 2; }
py tools/gpu.py "$@"
