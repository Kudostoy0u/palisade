#!/bin/bash
# Runs ON THE BUILD BOX as the "linker" for aarch64-apple-darwin. Links nothing: packs everything the linker was given, with its arguments,
# into the output file. tools/mac.sh unpacks that on the Mac and does the real link there (Apple's SDK stays on the Mac).
set -euo pipefail
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT; n=0; out=; args=()
for a in "$@"; do case "$a" in @*) while IFS= read -r l; do l="${l#\"}"; args+=("${l%\"}"); done < "${a#@}" ;; *) args+=("$a") ;; esac; done
pack() { n=$((n+1)); P="$(printf %04d $n)_$(basename "$1")"; cp "$1" "$T/$P"; }
i=0; while [ $i -lt ${#args[@]} ]; do a="${args[$i]}"
  case "$a" in
    -o) i=$((i+1)); out="${args[$i]}" ;;
    -isysroot|-L) i=$((i+1)) ;;
    -L*) ;;
    -Wl,-exported_symbols_list,*|-Wl,-order_file,*) f="${a##*,}"; pack "$f"; echo "${a%,*},$P" >> "$T/args" ;;
    -*) echo "$a" >> "$T/args" ;;
    *) if [ -f "$a" ]; then pack "$a"; echo "$P" >> "$T/args"; else echo "$a" >> "$T/args"; fi ;;
  esac; i=$((i+1)); done
tar -C "$T" -czf "$out" .
