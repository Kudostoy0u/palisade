#!/bin/sh
# rustc wrapper for our laptop: no Rust is compiled there, so that it stays quiet and free. Everything compiles on the AWS box, the macOS game included.
# Only cargo's harmless questions (-vV, --print) pass. The Director alone may set PAL_LOCAL_OK=director for a build the box cannot do.
case " $* " in *" -vV "*|*" --print"*|*" --version "*) exec "$@";; esac
if [ "$PAL_LOCAL_OK" != director ]; then
  echo "error: no Rust compiles on the owner's laptop (${CARGO_PKG_NAME:-crate}). Use tools/remote.sh cargo ...; for the game itself see docs/ORG.md, Where work runs. Do not work around this." >&2; exit 1
fi
exec /usr/bin/nice -n 15 "$@"
