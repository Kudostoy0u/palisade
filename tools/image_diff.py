#!/usr/bin/env python3
"""Perceptual image comparison and contact sheets (numpy + Pillow).
  image_diff.py golden.png new.png [--heat heat.png] [--mean 1.0 --changed 2.0 --tile 8.0]
  image_diff.py --sheet out.png a.png b.png ... [--cols 4 --width 480] [--visible pal_gear,pal_ui]      also: tools/sheet.sh out.png a.png ...
      Refuses (exit 1, nothing written) captures without a stamp, and captures of a build whose visible crates have changed since (tools/stamp.py).
      --preview: pictures that are not game captures, such as CPU previews. They are labelled so; a stamped capture is not accepted there.
Colour distance is Euclidean in OKLab x100 (about 2 = just noticeable) after a small blur that hides temporal-AA shimmer.
  mean     average distance: overall grade, exposure or lighting change
  changed  % of pixels further than 5: how much of the picture moved
  tile     worst mean over a 1/16-width tile: catches one missing or broken object that the averages hide
Exit: 0 same, 1 different, 2 unreadable or size mismatch."""
import argparse, os, sys, time
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

LIMITS = dict(mean=1.0, changed=2.0, tile=8.0)
_M1 = np.array([[.4122214708, .5363325363, .0514459929], [.2119034982, .6806995451, .1073969566], [.0883024619, .2817188376, .6299787005]], np.float32)
_M2 = np.array([[.2104542553, .7936177850, -.0040720468], [1.9779984951, -2.4285922050, .4505937099], [.0259040371, .7827717662, -.8086757660]], np.float32)


def oklab(im):
    x = np.asarray(im.convert("RGB").filter(ImageFilter.GaussianBlur(max(1.0, im.width / 900))), np.float32) / 255
    x = np.where(x <= .04045, x / 12.92, ((x + .055) / 1.055) ** 2.4)
    return np.cbrt(x @ _M1.T) @ _M2.T * 100


def compare(a, b):
    """({mean, changed, tile, at}, distance map). Images must have equal size."""
    d = np.sqrt(((oklab(a) - oklab(b)) ** 2).sum(-1)); n = max(4, a.width // 32)
    h, w = d.shape[0] // n * n, d.shape[1] // n * n
    q = d[:h, :w].reshape(h // n, n, w // n, n).mean((1, 3))
    t = (q[:-1, :-1] + q[1:, :-1] + q[:-1, 1:] + q[1:, 1:]) / 4            # half-overlapping tiles: nothing hides on a tile border
    y, x = np.unravel_index(t.argmax(), t.shape)
    return dict(mean=float(d.mean()), changed=float((d > 5).mean() * 100), tile=float(t.max()), at=(int(x * n), int(y * n), n * 2)), d


def verdict(m, lim): return [f"{k} {m[k]:.2f} > {lim[k]}" for k in ("mean", "changed", "tile") if m[k] > lim[k]]


def heat(b, d, at):
    """The new image in grey with differences in red and the worst tile outlined."""
    g = np.asarray(b.convert("L"), np.float32)[..., None].repeat(3, -1) * .45; k = np.clip(d / 20, 0, 1)[..., None]
    im = Image.fromarray((g * (1 - k) + np.array([255, 60, 30], np.float32) * k).astype(np.uint8)); x, y, n = at
    ImageDraw.Draw(im).rectangle([x, y, x + n, y + n], outline=(255, 220, 0), width=max(2, b.width // 400)); return im


def sheet(cells, out, cols=4, width=480):
    """cells = [(image, caption, bad)] -> one labelled PNG."""
    if not cells: return
    try: font = ImageFont.load_default(size=max(12, width // 26))
    except TypeError: font = ImageFont.load_default()
    lab = max(20, width // 16); ims = [im.convert("RGB").resize((width, max(1, round(im.height * width / im.width))), Image.LANCZOS) for im, _, _ in cells]
    cols = min(cols, len(cells)); rows = [range(i, min(i + cols, len(cells))) for i in range(0, len(cells), cols)]
    hs = [max(ims[i].height for i in r) + lab + 6 for r in rows]
    s = Image.new("RGB", (cols * (width + 6) + 6, sum(hs) + 6), (24, 26, 34)); dr = ImageDraw.Draw(s); y = 6
    for r, h in zip(rows, hs):
        for c, i in enumerate(r):
            x = 6 + c * (width + 6); s.paste(ims[i], (x, y + lab)); dr.text((x + 4, y + 2), cells[i][1], font=font, fill=(255, 107, 74) if cells[i][2] else (240, 234, 222))
        y += h
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True); s.save(out)


def load(p):
    try: im = Image.open(p); im.load(); return im
    except (OSError, SyntaxError, ValueError) as e: print(f"cannot read {p}: {e}", file=sys.stderr); return None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("images", nargs="+"); ap.add_argument("--heat"); ap.add_argument("--sheet"); ap.add_argument("--visible"); ap.add_argument("--preview", action="store_true"); ap.add_argument("--cols", type=int, default=4); ap.add_argument("--width", type=int, default=480)
    for k, v in LIMITS.items(): ap.add_argument(f"--{k}", type=float, default=v)
    a = ap.parse_args()
    ims = [load(p) for p in a.images]
    if any(i is None for i in ims): sys.exit(2)
    if a.sheet:
        import stamp as T
        name = lambda p: os.path.splitext(os.path.basename(p))[0]; st = [T.read(p) for p in a.images]; bad = {}
        if a.preview: bad = {p: ["is a game capture: leave out --preview"] for p, s in zip(a.images, st) if s}; caps = [f"{name(p)}: PREVIEW, not the game" for p in a.images]
        else:
            now = T.live(); vis = a.visible.split(",") if a.visible else None; bad = {p: w for p in a.images if (w := T.problems(p, vis, now))}
            caps = [f"{name(p)}  built {time.strftime('%d %b %H:%M', time.localtime(s.get('built', 0)))}" if s else "" for p, s in zip(a.images, st)]
        if bad:
            for p, w in bad.items(): print(f"REFUSED {p}: {'; '.join(w)}", file=sys.stderr)
            print(f"no sheet written: {len(bad)} of {len(ims)} pictures do not show the current game. Capture them again.", file=sys.stderr); sys.exit(1)
        sheet([(i, c, False) for i, c in zip(ims, caps)], a.sheet, a.cols, a.width); return print(a.sheet)
    if len(ims) != 2: ap.error("give exactly two images, or use --sheet")
    if ims[0].size != ims[1].size: print(f"size mismatch {ims[0].size} vs {ims[1].size}", file=sys.stderr); sys.exit(2)
    m, d = compare(*ims); v = verdict(m, {k: getattr(a, k) for k in LIMITS})
    if a.heat: heat(ims[1], d, m["at"]).save(a.heat)
    print(f"{'DIFFERENT: ' + ', '.join(v) if v else 'same'}  mean {m['mean']:.3f}  changed {m['changed']:.2f}%  tile {m['tile']:.2f} at {m['at'][:2]}")
    sys.exit(1 if v else 0)


if __name__ == "__main__": main()
