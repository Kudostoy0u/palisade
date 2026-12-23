#!/usr/bin/env python3
"""Contact sheets for one gate round: sheet.png (all stills), one sheet per motion strip, and grey thumbnails of the 3 m pictures."""
import glob, os, sys
from PIL import Image

def sheet(names, cols, w, out):
    ims = [Image.open(n).convert("RGB") for n in names]
    if not ims: return
    h = w * ims[0].height // ims[0].width; s = Image.new("RGB", (cols * w, (len(ims) + cols - 1) // cols * h))
    for i, m in enumerate(ims): s.paste(m.resize((w, h), Image.LANCZOS), (i % cols * w, i // cols * h))
    s.save(out)

d = sys.argv[1]; seen = []
for k in ("strip", "jump", "drift"):
    v = sorted(glob.glob(f"{d}/{k}_[0-9]*.png")); seen += v; sheet(v, 4, 640, f"{d}/{k}.png")
play = [f"{d}/{l}_{m}m_{s}_play.png" for l in ("sun", "shade") for s in ("front", "back") for m in (1, 3, 15)]
play = [f for f in play if os.path.exists(f)] or sorted(glob.glob(d + "/*_play.png")); seen += play; sheet(play, 3, 800, d + "/sheet_play.png")
rest = [f"{d}/{l}_{m}m_{s}.png" for l in ("sun", "shade") for s in ("front", "back") for m in (1, 3, 15)]
rest = [f for f in rest if os.path.exists(f)] or [f for f in sorted(glob.glob(d + "/*.png")) if f not in seen and not os.path.basename(f).startswith("sheet")]
sheet(rest, 3, 800, d + "/sheet.png")
if glob.glob(d + "/jump_*.png"):
    for s in ("front", "back"):
        f = f"{d}/sun_3m_{s}.png"
        if os.path.exists(f): m = Image.open(f).convert("L"); m.resize((256, 256 * m.height // m.width), Image.LANCZOS).save(f"{d}/thumb_{s}.png")
