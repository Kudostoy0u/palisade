#!/bin/bash
# Run a Python script on the build box instead of this Mac. Only the files it wrote come back, to the same places in its folder.
#   tools/remote_py.sh [--with PATH]... [--limit MINUTES] SCRIPT.py [arguments]
# The text files of the script's own folder go along, so `import kit2` from there works, and it runs in that folder. Our internet line is slow, so pictures, arrays and other
# binaries go only when you name them: --with PATH. A file from the script's folder keeps its place, anything else arrives as ./<name>.
# Use relative paths: /private/tmp or /Users do not exist on the box. Python 3.12 with numpy and Pillow; no scipy, OpenCV or matplotlib. macOS fonts are replaced by Pillow's own one.
# A script sees 12 processors (PAL_PY_CPUS=16 at most) and gives way to builds. Limit 60 minutes unless you say so.
# Exit: the script's own code; 2 wrong call, 3 no box, 6 a Python library is missing on the box.
set -euo pipefail
S=~/.palisade; W=(); M=60
while [ $# -gt 0 ]; do case "$1" in -h|--help) sed -n 2,9p "$0"; exit 0 ;; --with) W+=("$2"); shift 2 ;; --limit) M=$2; shift 2 ;; *) break ;; esac; done
[ $# -gt 0 ] && [ -f "$1" ] || { echo "remote_py: which script? See --help" >&2; exit 2; }; [[ "$M" =~ ^[0-9]+$ ]] || { echo "remote_py: --limit takes minutes" >&2; exit 2; }
TOOLS="$(cd "$(dirname "$0")" && pwd -P)"; D="$(cd "$(dirname "$1")" && pwd -P)"; N=$(basename "$1"); shift; case "$D" in "$HOME"|/|/private/tmp|*/scratchpad) echo "remote_py: put the script into a folder of its own, everything in $D would be sent" >&2; exit 2 ;; esac
! grep -nE '(/private/tmp|/Users|/tmp/claude)' "$D/$N" >&2 || echo "remote_py: the lines above name folders of this Mac; they do not exist on the box" >&2
CM="$S/cm.$$"; O=(-i "$S/key" -o UserKnownHostsFile="$S/known_hosts" -o StrictHostKeyChecking=accept-new -o ConnectTimeout=10 -o ServerAliveInterval=30 -o LogLevel=ERROR -o ControlMaster=auto -o ControlPath="$CM" -o ControlPersist=30)
RS="ssh -i $S/key -o UserKnownHostsFile=$S/known_hosts -o StrictHostKeyChecking=accept-new -o LogLevel=ERROR -o ControlPath=$CM"; H=$(cat "$S/host.py" 2>/dev/null || cat "$S/host" 2>/dev/null || true); trap 'ssh -o ControlPath="$CM" -O exit box >/dev/null 2>&1 || true' EXIT
[ -n "$H" ] && ssh "${O[@]}" ubuntu@"$H" test -e /work/.ready 2>/dev/null || { echo "remote box is not running; ask the Director (do not run it here instead)" >&2; exit 3; }
( PAL_BOX=1; . "$TOOLS/_py.sh"; py tools/hold.py wait box python )
R=/work/py/$(printf %s "$D" | shasum | cut -c1-12); T0=$SECONDS; J=$$.$RANDOM; ssh "${O[@]}" ubuntu@"$H" "mkdir -p $R"
X=(); for x in png jpg jpeg webp gif tif bmp exr mp4 mov wav npy npz pkl bin tgz gz zip tar dmg pdf blend; do X+=(--exclude "*.$x"); done
rsync -az --max-size=5m --exclude target --exclude shots --exclude __pycache__ --exclude .git --exclude OWNER "${X[@]}" -e "$RS" "$D/" ubuntu@"$H":"$R/"; rsync -az -e "$RS" "$TOOLS/box_py/" ubuntu@"$H":/work/py/lib/
for w in ${W[@]+"${W[@]}"}; do [ -e "$w" ] || { [ -e "$D/$w" ] && w="$D/$w" || { echo "remote_py: no $w" >&2; exit 2; }; }; w="$(cd "$(dirname "$w")" && pwd -P)/$(basename "$w")"
  case "$w" in "$D/"*) (cd "$D" && rsync -azR --exclude target -e "$RS" "./${w#"$D/"}" ubuntu@"$H":"$R/") ;; *) rsync -az --exclude target -e "$RS" "$w" ubuntu@"$H":"$R/" ;; esac; done
T1=$SECONDS; rc=0; A=$(printf '%q ' "$N" "$@")
ssh "${O[@]}" ubuntu@"$H" "exec -a pal-job bash -c 'cd $R && touch .start.$J; if [ -f /work/bin/rank.sh ]; then . /work/bin/rank.sh; pal_group long py_$(basename "$R") \$\$; fi; export PYTHONUNBUFFERED=1 PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=/work/py/lib PAL_PY_CPUS=${PAL_PY_CPUS:-12} OPENBLAS_NUM_THREADS=${PAL_PY_CPUS:-12} OMP_NUM_THREADS=${PAL_PY_CPUS:-12}; exec nice -n 12 timeout ${M}m python3 \"\$@\" 2> >(tee .err.$J >&2)' pal-job $A" || rc=$?
T2=$SECONDS; if ssh "${O[@]}" ubuntu@"$H" "grep -q '^ModuleNotFoundError' $R/.err.$J 2>/dev/null"; then echo "remote_py: a Python library is missing on the box. Tell Tooling, do not run it here instead" >&2; [ $rc = 0 ] || rc=6; fi
L=$(ssh "${O[@]}" ubuntu@"$H" "cd $R && find . -type f -newer .start.$J ! -name '.start.*' ! -name '.err.*' ! -path '*/__pycache__/*' -printf '%P\n'"); [ -z "$L" ] || printf '%s\n' "$L" | rsync -az -e "$RS" --files-from=- ubuntu@"$H":"$R/" "$D/"
printf '{"when":%s,"kind":"box","who":"py:%s","wait":%s,"run":%s,"back":%s,"code":%s}\n' "$(date +%s)" "$(printf %s "$N" | tr -cd 'A-Za-z0-9_.-')" "$((T1-T0))" "$((T2-T1))" "$((SECONDS-T2))" "$rc" >> "$S/waits.jsonl"
echo "remote_py: sent $((T1-T0)) s, ran $((T2-T1)) s, back $((SECONDS-T2)) s ($(printf '%s' "$L" | grep -c . || true) files)" >&2; exit $rc
