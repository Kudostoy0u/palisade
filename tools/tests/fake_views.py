"""Stand-in for the three game views of picture.py: simple pictures plus class masks. argv[1] = what is wrong with them."""
import sys
from PIL import Image, ImageDraw
kind, a = sys.argv[1], sys.argv[2:]; val = lambda k: a[a.index(k) + 1]
if kind == "crash": sys.exit(101)
assert "--shot-mask" in a; w, h = map(int, val("--size").split("x")); dx = 50 if kind == "moved" else 0
for view in val("--headless-shot").split(","):
    for mask in (False, True):
        im = Image.new("RGB", (w, h), (0, 0, 0) if mask else (120, 170, 230)); d = ImageDraw.Draw(im); d.rectangle([0, h // 2, w, h], fill=(153, 99, 255) if mask else (80, 140, 40))
        def box(cls, x, y, bw, bh, colour): d.rectangle([x + dx, y, x + dx + bw, y + bh], fill=(cls, 120, 80) if mask else (30, 30, 200) if kind == "recoloured" else colour)
        if kind != "nothing":
            for i in range(4):
                if not (kind == "half_houses" and i % 2 == 0 or view != "town"): box(51, 60 + i * 280, 300, 240, 200, (220, 210, 190))
                if kind != "no_leaves" and view == "forest": box(102, 40 + i * 290, 150, 230, 300, (30, 90, 30))
                if kind != "no_people" and view == "lineup": box(255, 100 + i * 280, 400, 70, 240, (200, 90, 60))
        if not (kind == "no_mask" and mask or kind == "no_picture" and not mask): im.save(f"{val('--out')}/{view}{'.mask' if mask else ''}.png")
