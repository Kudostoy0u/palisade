#!/usr/bin/env python3
"""Does this build really draw people, trees and houses? The one picture check before a green copy is promoted (called by green.sh).
  tools/picture.sh <tree>                     tree = the candidate copy, normally .../Palisade-dev/next
  tools/picture.sh --judge <folder>           judge pictures that exist (no build, no capture, reference unchanged)
  tools/picture.sh --accept "<reason>"        the last failed pictures are intended: LOOK at the sheet first. They become the reference.
1. Rendering's crates/pal_render/tests/draws.rs in that tree: every way a mesh reaches the screen shows its colour.
2. Three fixed game views on this Mac (town, world_quillhaven for trees, lineup), each with the renderer's class mask: what every pixel IS, taken from what was really drawn.
   New colours or light change nothing here; missing things do. FAIL when
   - a view shows less of its main class than the floor below (works without a reference), or
   - one class fills more than 70 % of it: the camera sits inside something, so the view proves nothing, or
   - a class lost at least 25 % of its area against the last good build AND one connected gap of at least 5 % of the picture opened where objects were, or
   - a class that covered at least 1 % of the picture lost at least 80 % of its area.
Not covered: glass, water, holograms, particles, the Squall, and anything beyond 150 m.
A pass saves the pictures as the new reference. Exit: 0 pass, 1 the picture is broken, 2 could not run. Both 1 and 2 must stop a promotion."""
import argparse, os, shlex, shutil, sys, time
import numpy as np
from PIL import Image
import pallib as P, image_diff as D

HOME = os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev"); REF = os.path.join(HOME, "picture"); NEW = os.path.join(HOME, "picture_new")
CLASSES = {"houses and props": .2, "leaves": .4, "people": 1.0}                      # red channel of the mask, pal_render light.metal
FLOORS = {"town": ("houses and props", 3.0), "world_quillhaven": ("leaves", 5.0), "lineup": ("people", 1.0)}    # % of the picture
LOST, GAP, SMALL, TILE = 25.0, 5.0, 0.5, 40; GONE, SEEN = 80.0, 1.0; BLOCKED = 70.0


def classes(path):
    """{class: bool map}. Only pixels whose 3x3 neighbourhood has one class count, so blended grass tips and edges do not."""
    a = np.asarray(Image.open(path).convert("RGB"), np.int16)[..., 0]; p = np.pad(a, 1, mode="edge"); w = np.stack([p[y:y + a.shape[0], x:x + a.shape[1]] for y in range(3) for x in range(3)]); flat = w.max(0) - w.min(0) <= 6
    return {k: (abs(a - v * 255) <= 10) & flat for k, v in CLASSES.items()}


def tiles(m):
    h, w = m.shape[0] // TILE * TILE, m.shape[1] // TILE * TILE; return m[:h, :w].reshape(h // TILE, TILE, w // TILE, TILE).mean((1, 3))


def largest(b):
    """Tiles in the largest connected group."""
    b = b.copy(); best = 0
    for y, x in zip(*np.nonzero(b)):
        if not b[y, x]: continue
        n, todo = 0, [(y, x)]; b[y, x] = False
        while todo:
            i, j = todo.pop(); n += 1
            for u, v in ((i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)):
                if 0 <= u < b.shape[0] and 0 <= v < b.shape[1] and b[u, v]: b[u, v] = False; todo.append((u, v))
        best = max(best, n)
    return best


def area(m): return float(m.mean() * 100)


def judge(view, new, ref=None):
    """(failures, [line about each class]) for one view; `new` and `ref` are class maps."""
    F, info = [], [f"{k} {area(m):.1f} %" for k, m in new.items()]
    if view in FLOORS and area(new[FLOORS[view][0]]) < FLOORS[view][1]: F.append(f"{FLOORS[view][0]} cover {area(new[FLOORS[view][0]]):.1f} % of the picture, at least {FLOORS[view][1]:g} % expected")
    F += [f"{k} fill {area(m):.0f} % of the picture: the camera is inside something" for k, m in new.items() if area(m) > BLOCKED]
    if ref is None: return F, info
    if next(iter(ref.values())).shape != next(iter(new.values())).shape: return F + ["another picture size than the reference"], info
    gap = (tiles(np.any(list(ref.values()), 0)) > .4) & (tiles(np.any(list(new.values()), 0)) < .1); hole = largest(gap) / gap.size * 100; info = []
    for k in CLASSES:
        a, b = area(ref[k]), area(new[k]); lost = (1 - b / a) * 100 if a >= SMALL else 0; info.append(f"{k} {a:.1f} -> {b:.1f} %")
        if lost >= LOST and hole >= GAP: F.append(f"{k}: {lost:.0f} % of their area is gone, with a gap of {hole:.0f} % of the picture")
        elif lost >= GONE and a >= SEEN: F.append(f"{k}: {lost:.0f} % of their area is gone")
    return F, info


def have(d): return all(os.path.exists(os.path.join(d, v + s)) for v in FLOORS for s in (".png", ".mask.png"))


def check(folder, ref):
    """Judge a folder. Returns (exit code, sheet path)."""
    cells, code, old = [], 0, have(ref)
    if not old: P.warn("no reference yet: only the floors are checked")
    for v in FLOORS:
        pic, mask = (os.path.join(folder, v + s) for s in (".png", ".mask.png"))
        if any(not os.path.exists(p) or D.load(p) is None for p in (pic, mask)): P.fail(f"{v}: no picture or no mask was written"); return 2, None
        F, info = judge(v, classes(mask), classes(os.path.join(ref, v + ".mask.png")) if old else None)
        (P.fail if F else P.ok)(f"{v}: {'; '.join(F) if F else ', '.join(info)}"); code |= bool(F)
        if F: P.info(", ".join(info))
        if old: cells.append((D.load(os.path.join(ref, v + ".png")), f"{v}: last good", False))
        cells += [(D.load(pic), f"{v}: this build", bool(F)), (D.load(mask), f"{v}: what is drawn", bool(F))]
    out = os.path.join(folder, "sheet.png"); D.sheet(cells, out, 3 if old else 2, 560); return code, out


def keep(folder, note):
    """Make these pictures the reference; whole folders are swapped, so nobody reads half of one."""
    new, old = REF + ".new", REF + ".old"; shutil.rmtree(new, ignore_errors=True); shutil.rmtree(old, ignore_errors=True); os.makedirs(new)
    for v in FLOORS:
        for s in (".png", ".mask.png"): shutil.copyfile(os.path.join(folder, v + s), os.path.join(new, v + s))
    P.save_json(os.path.join(new, "about.json"), dict(when=time.time(), note=note))
    if os.path.isdir(REF): os.rename(REF, old)
    os.rename(new, REF)


def draws(tree):
    """Rendering's test in that tree, in the build folder of the candidate copy."""
    P.head("every mesh path draws"); code, log, secs, to = P.mac_cargo("test", "-p", "pal_render", "--test", "draws", cwd=tree, timeout=3600)
    if code == 0 and not to and "1 passed" in log: P.ok(f"draws.rs passes ({secs:.0f} s)"); return 0
    red = "test result: FAILED" in log; P.fail("draws.rs " + ("timed out" if to else "failed" if red else "could not run")); [P.info(l) for l in [l for l in log.splitlines() if any(w in l for w in ("% red", "error", "panicked", "mac.sh"))][:8]]; return 1 if red else 2


def capture(cmd):
    P.head("three game views"); shutil.rmtree(NEW, ignore_errors=True); os.makedirs(NEW)
    try:        # green.sh -> mac.sh builds first and then takes the GPU slot by itself: holding it here would block everybody during the build
        code, log, _, to = P.run([*cmd, "--headless-shot", ",".join(FLOORS), "--shot-mask", "--seed", "7", "--size", "1280x832", "--mute", "--out", NEW], timeout=3600)
    except TimeoutError as e: P.fail(str(e)); return 2
    if code or to: P.fail("the capture " + ("timed out" if to else f"ended with exit code {code}")); [P.info(l) for l in log.splitlines()[-6:]]; return 2
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("tree", nargs="?"); ap.add_argument("--judge"); ap.add_argument("--accept"); a = ap.parse_args()
    if a.judge: code, sheet = check(a.judge, REF); P.info(f"look: {sheet}") if sheet else None; sys.exit(code)
    if a.accept is not None:
        if len(a.accept.strip()) < 8: P.fail("give a reason"); sys.exit(2)
        if not have(NEW): P.fail("there are no pictures to accept"); sys.exit(2)
        if bad := [f"{v}: {f}" for v in FLOORS for f in judge(v, classes(os.path.join(NEW, v + ".mask.png")))[0]]: [P.fail(b) for b in bad]; P.info("below the floor: this cannot be accepted"); sys.exit(1)
        keep(NEW, a.accept); P.ok(f"new reference: {a.accept}"); return
    if not a.tree or not os.path.isdir(os.path.join(a.tree, "crates")): P.fail("name the tree to check"); sys.exit(2)
    P.disk_guard(); fake = os.environ.get("PAL_PICTURE_CMD")                            # the self-test replaces the build and the capture
    code = 0 if fake else draws(a.tree); sheet = None
    if code == 0: code = capture(shlex.split(fake) if fake else [P.rp("crates", "pal_app", "scripts", "green.sh"), "run-next"])
    if code == 0: code, sheet = check(NEW, REF)
    if code == 0: keep(NEW, "passed")
    if sheet: P.info(f"look: {sheet}")
    if code == 1 and sheet: P.info('if this is intended: tools/picture.sh --accept "<reason>", then promote again')
    P.head(("PASS", "FAILED: do not promote", "COULD NOT CHECK: do not promote")[code]); sys.exit(code)


if __name__ == "__main__": main()
