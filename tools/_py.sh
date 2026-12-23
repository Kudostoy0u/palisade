# Sourced by the wrappers: finds a Python 3.11+ (with numpy + Pillow when NEED_IMG=1) and runs a tool from the workspace root.
set -u
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 2
export PYTHONDONTWRITEBYTECODE=1
py() {
  local want="import sys, tomllib; assert sys.version_info >= (3, 11)" p
  [ "${NEED_IMG:-0}" = 1 ] && want="$want; import numpy, PIL"
  for p in "${PAL_PYTHON:-}" python3 "$HOME/miniforge3/bin/python3" /opt/homebrew/bin/python3 /usr/local/bin/python3; do
    [ -n "$p" ] && command -v "$p" >/dev/null 2>&1 && "$p" -c "$want" >/dev/null 2>&1 && { exec "$p" "$@"; }
  done
  echo "no suitable python3 (need: $want). Set PAL_PYTHON." >&2; exit 2
}
