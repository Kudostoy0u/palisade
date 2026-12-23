#!/bin/bash
# Stands in for ssh, rsync, flock, timeout and cargo in the tests of remote.sh and mac.sh: the "box" is a folder ($FAKE_BOX). Called through links with those names.
n=$(basename "$0"); say() { echo "$n $*" >> "$FAKE_BOX/log"; }
case "$n" in
flock) shift; exec "$@" ;;
timeout) shift; exec "$@" ;;
find) exec python3 -c '
import os, sys
a = sys.argv[1:]; new = a[a.index("-newer") + 1] if "-newer" in a else None; t = os.stat(new).st_mtime_ns if new else -1; pr = "-printf" in a
for top in a[:next(i for i, x in enumerate(a) if x.startswith("-"))]:
    for d, _, f in ([(os.path.dirname(top), 0, [os.path.basename(top)])] if os.path.isfile(top) else os.walk(top)):
        for x in f:
            p = os.path.join(d, x); s = os.stat(p)
            if s.st_mtime_ns > t: print(f"{s.st_size}\t{p}" if pr else p)' "$@" ;;
ssh) while [ $# -gt 0 ]; do case "$1" in -O) exit 0 ;; -i|-o) shift 2 ;; *) break ;; esac; done; shift; [ $# -gt 0 ] || exit 0
  say "$*" ; c="$*"; c=${c//\/work\//$FAKE_BOX/}; c=${c//exec -a pal-job/exec}; PATH="$FAKE_BIN:$PATH" exec bash -c "$c" ;;
rsync) say "$*"; a=(); while [ $# -gt 0 ]; do case "$1" in -e) shift ;; *) x=${1/#ubuntu@fake:\/work\//$FAKE_BOX/}; a+=("$x") ;; esac; shift; done; exec /usr/bin/rsync "${a[@]}" ;;
esac
