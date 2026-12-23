#!/usr/bin/env python3
"""Captions for captures. `stamp.py --source <copy>` records what a verified copy contains; `stamp.py a.png ...` appends a caption strip
(scenario, source hash and age, build time, capture time, and PAL_NOTE if set: missing packs, known faults) under each picture. The pixels of the picture stay as they are."""
import hashlib, os, sys, time
from PIL import Image, ImageDraw, ImageFont

G = os.environ.get("PAL_GREEN", os.path.expanduser("~/Library/Caches/Palisade-dev")) + "/good"
fmt = lambda x: time.strftime("%d %b %H:%M", time.localtime(x))
at = lambda f: fmt(os.path.getmtime(f)) if os.path.exists(f) else "?"

if len(sys.argv) > 2 and sys.argv[1] == "--source":
    g = sys.argv[2]; v = sorted(os.path.join(r, f) for r, _, fs in os.walk(g + "/crates") for f in fs if f.endswith((".rs", ".metal", ".toml")))
    h = hashlib.sha1()
    for f in v: h.update(os.path.relpath(f, g).encode()); h.update(open(f, "rb").read())
    n = max(v, key=os.path.getmtime)
    open(g + "/STAMP", "w").write(f"source {h.hexdigest()[:8]} verified {fmt(time.time())}, newest file {at(n)} {os.path.relpath(n, g)}\n"); sys.exit(0)

src = open(G + "/STAMP").read().strip() if os.path.exists(G + "/STAMP") else "source state unknown"
for f in sys.argv[1:]:
    im = Image.open(f).convert("RGB"); w, h = im.size; k = max(20, w // 80); made = at(f)
    o = Image.new("RGB", (w, h + k + 8), (16, 22, 38)); o.paste(im, (0, 0))
    scale = "0.48, the lowest a player sees" if f.endswith("_play.png") else "0.67"
    text = f"{os.path.basename(f)[:-4]}  |  internal scale {scale}  |  {src}  |  app built {at(G + '/target/mac/pal_app')}  |  captured {made}"
    if os.environ.get("PAL_NOTE"): text += "  |  " + os.environ["PAL_NOTE"]
    ImageDraw.Draw(o).text((10, h + 3), text, fill=(235, 228, 208), font=ImageFont.load_default(k * 0.68)); o.save(f)
