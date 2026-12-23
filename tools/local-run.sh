#!/bin/sh
# cargo run/test runner on the laptop: same rule for already-built binaries.
if [ -z "$PAL_LOCAL_OK" ]; then case "$CARGO_PKG_NAME" in pal_app|pal_render|pal_ui|pal_audio|"") ;; pal_*)
  echo "error: run this on the AWS box: tools/remote.sh cargo ... -p $CARGO_PKG_NAME  (docs/ORG.md, Where work runs)" >&2; exit 1;; esac; fi
exec /usr/bin/nice -n 15 "$@"
