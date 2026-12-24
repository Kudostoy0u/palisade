#!/bin/bash
# Turn numbered frames into a clip and remove those frames, but only when the clip is proven complete. Frames of films fill this Mac's disk.
#   tools/encode.sh [--fps 60] [--sound FILE] [--keep] 'FOLDER/shot_%04d.png' OUT.mp4
#   tools/gpu.sh tools/encode.sh --mac [...]     with this Mac's video hardware: hardly any processor time. Only inside the GPU slot. Its check counts the pictures in the clip and decodes the last second only.
# The clip is decoded once from start to end: it must hold exactly as many frames as there are pictures. Otherwise the frames stay and the exit code is 1.
# Only frames matching the pattern that went into the clip are removed. Stills you want to keep: copy them out first, or --keep.
( . "$(dirname "$0")/_py.sh" )      # waits during a measuring window
set -euo pipefail
FPS=60; SND=; KEEP=; MAC=; while [ $# -gt 0 ]; do case "$1" in -h|--help) sed -n 2,6p "$0"; exit 0 ;; --fps) FPS=$2; shift 2 ;; --sound) SND=$2; shift 2 ;; --keep) KEEP=1; shift ;; --mac) MAC=1; shift ;; *) break ;; esac; done
[ $# = 2 ] && [[ "$1" == *%0?d* ]] && [[ "$2" == *.mp4 ]] || { sed -n 2,6p "$0" >&2; exit 2; }
exec /usr/bin/nice -n 15 python3 - "$1" "$2" "$FPS" "$SND" "$KEEP" "$MAC" "$(cd "$(dirname "$0")" && pwd)" <<'PY'
import os, re, subprocess, sys
pat, out, fps, snd, keep, mac, tools = sys.argv[1:]; d, n = os.path.split(pat); a, w, b = re.fullmatch(r"(.*)%0(\d)d(.*)", n).groups(); rx = re.compile(re.escape(a) + r"(\d{" + w + r",})" + re.escape(b)); have = sorted((int(m[1]), f) for f in os.listdir(d or ".") if (m := rx.fullmatch(f)))
if not have: sys.exit("encode: no frames match " + pat)
if mac:
    sys.path.insert(0, tools); sys.dont_write_bytecode = True; import pallib as P
    try: slot = P._ancestor(int(open(P.GPU_LOCK + "/pid").read()))
    except (OSError, ValueError): slot = False
    if not slot: print("encode: --mac runs only inside the GPU slot: tools/gpu.sh tools/encode.sh --mac ...", file=sys.stderr); sys.exit(2)
first = have[0][0]; run = [f for i, (k, f) in enumerate(have) if k == first + i]
if len(run) != len(have): print(f"encode: frame {first + len(run)} is missing, the {len(have) - len(run)} frames after it are neither used nor removed", file=sys.stderr)
ff = next((p for p in ("/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg") if os.path.exists(p)), "ffmpeg"); tmp = out + ".part.mp4"; os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
pad = "pad=ceil(iw/2)*2:ceil(ih/2)*2"; how = ["-vf", pad, "-pix_fmt", "yuv420p", "-crf", "17"]
if mac: how = ["-vf", pad + ",scale=out_color_matrix=bt709:out_range=tv,format=nv12", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-c:v", "h264_videotoolbox", "-b:v", "32M", "-maxrate", "48M", "-bufsize", "64M", "-profile:v", "high", "-movflags", "+faststart"]
c = subprocess.run([ff, "-y", "-loglevel", "error", *(["-threads", "1"] if mac else []), "-framerate", fps, "-start_number", str(first), "-i", pat, *(["-i", snd, "-shortest"] if snd else []), "-frames:v", str(len(run)), *how, tmp])
if mac:
    n = subprocess.run([ff[:-6] + "ffprobe", "-v", "error", "-select_streams", "v:0", "-count_packets", "-show_entries", "stream=nb_read_packets", "-of", "csv=p=0", tmp], capture_output=True, text=True); got = [int(x) for x in re.findall(r"\d+", n.stdout)[:1]] or [0]
    p = subprocess.run([ff, "-v", "error", "-threads", "1", "-sseof", "-1", "-i", tmp, "-map", "0:v", "-f", "null", "-"], capture_output=True, text=True)
else: p = subprocess.run([ff, "-v", "error", "-i", tmp, "-map", "0:v", "-f", "null", "-progress", "-", "-"], capture_output=True, text=True); got = [int(x) for x in re.findall(r"^frame=\s*(\d+)", p.stdout, re.M)][-1:] or [0]
if c.returncode or p.returncode or p.stderr.strip() or got[0] != len(run): sys.exit(f"encode: the clip holds {got[0]} of {len(run)} frames or is damaged; the frames stay. {p.stderr[:200]}")
os.replace(tmp, out); size = sum(os.path.getsize(os.path.join(d, f)) for f in run)
if not keep: [os.unlink(os.path.join(d, f)) for f in run]
print(f"encode: {out}, {len(run)} frames, {os.path.getsize(out) / 1e6:.1f} MB; {size / 1e6:.0f} MB of frames {'kept' if keep else 'removed'}")
PY
