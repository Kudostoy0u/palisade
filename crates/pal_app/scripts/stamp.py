#!/usr/bin/env python3
"""Captions for captures. `stamp.py --source <copy> [line ...]` records what a verified copy contains (the lines say what was tested); `stamp.py a.png ...` appends a caption strip
(scenario, source hash and age, build time, capture time, and PAL_NOTE if set: missing packs, known faults) under each picture. The pixels of the picture stay as they are."""
import hashlib, os, sys, time
from PIL import Image, ImageDraw, ImageFont, PngImagePlugin

def keep(im):
    """The text chunks of a PNG (the game's own stamp, which tools/sheet.sh reads), to be saved with the new picture."""
    t = PngImagePlugin.PngInfo(); [t.add_text(k, v) for k, v in getattr(im, "text", {}).items()]; return t

G = os.environ.get("PAL_GREEN", os.path.expanduser("~/Library/Caches/Palisade-dev")) + "/good"
fmt = lambda x: time.strftime("%d %b %H:%M", time.localtime(x))
at = lambda f: fmt(os.path.getmtime(f)) if os.path.exists(f) else "?"

if len(sys.argv) > 2 and sys.argv[1] in ("--source", "--hash"): # --hash <copy>: only prints the source hash
    g = sys.argv[2]; v = sorted(os.path.join(r, f) for r, _, fs in os.walk(g + "/crates") for f in fs if f.endswith((".rs", ".metal", ".toml")))
    h = hashlib.sha1()
    for f in v: h.update(os.path.relpath(f, g).encode()); h.update(open(f, "rb").read())
    if sys.argv[1] == "--hash": print(h.hexdigest()[:8]); sys.exit(0)
    n = max(v, key=os.path.getmtime)
    open(g + "/STAMP", "w").write(f"source {h.hexdigest()[:8]} verified {fmt(time.time())}, newest file {at(n)} {os.path.relpath(n, g)}\n" + "".join(l + "\n" for l in sys.argv[3:])); sys.exit(0)

# PAL_LIVE=<program>: pictures of a trial build of the live tree. They must not carry the name of the verified copy.
live = os.environ.get("PAL_LIVE"); app = live or G + "/target/mac/pal_app"
src = "live tree, NOT a promoted build" if live else open(G + "/STAMP").read().strip().splitlines()[0] if os.path.exists(G + "/STAMP") else "source state unknown"
for f in sys.argv[1:]:
    raw = Image.open(f); note = keep(raw); im = raw.convert("RGB"); w, h = im.size; k = max(20, w // 80); made = at(f)
    o = Image.new("RGB", (w, h + k + 8), (16, 22, 38)); o.paste(im, (0, 0))
    scale = "0.48, the lowest a player sees" if f.endswith("_play.png") else "0.67"
    text = f"{os.path.basename(f)[:-4]}  |  internal scale {scale}  |  {src}  |  app built {at(app)}  |  captured {made}"
    if os.environ.get("PAL_NOTE"): text += "  |  " + os.environ["PAL_NOTE"]
    ImageDraw.Draw(o).text((10, h + 3), text, fill=(235, 228, 208), font=ImageFont.load_default(k * 0.68)); o.save(f, pnginfo=note)
