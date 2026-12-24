#!/usr/bin/env python3
"""60 fps clips of the real game, from the verified copy (see crates/pal_app/scripts/green.sh). Every frame is one 1/60 s step of the game.
  film.py run sprint            each clip from the side and from the gameplay camera, at 1x and quarter speed -> shots/pal_character/film/<round>_<clip>_<camera>[_slow].mp4
  film.py --round r02 sprint    --size 1280x720 --seed 7        film.py --list
Never compiles on this Mac. Before filming, in the tree to be filmed:  tools/mac.sh build -p pal_app && crates/pal_app/scripts/bake.sh   (both run on the build box)
  --script FILE --frames N   films any script of the game, e.g. qa/scripts/first20.txt, as clip "script", as its own camera sees it. Filming starts at a line "# film", without one
                     after the first "play". From there every "wait S" is filmed, all other commands run between two frames; what is left of N is filmed at the end.
  --tree live        the program of this tree (default: the verified copy). Stops (exit 2) when a program or its sources do not match.
Waits in the GPU queue (tools/gpu.py). Keep a run under 2 minutes: about 3.5 frames a second, so one long clip and one camera at a time (--cam side). Deletes nothing; frames are overwritten by the next run."""
import argparse, os, pathlib, subprocess, sys, tempfile, time
ROOT = pathlib.Path(__file__).resolve().parents[3]; FFMPEG = "/opt/homebrew/bin/ffmpeg"
SETUP = "freeze on; god on; hud off; storm off; spot open; wait 0.8"
# name: (frames, commands before the film, [(frame, command)])
CLIPS = {
    "run": (156, "", [(18, "hold Forward 1.6")]),
    "sprint": (190, "", [(18, "hold Forward 2.1; hold Sprint 2.1")]),
    "run_sprint": (170, "", [(6, "hold Forward 2.3"), (54, "hold Sprint 1.5")]),
    "turns": (190, "", [(6, "hold Forward 3.0"), (48, "look 90 0 0.25"), (108, "look -180 0 0.4")]),
    # the moment a sprint starts, close
    "sprint_start": (75, "", [(12, "hold Forward 1.2; hold Sprint 1.2")]),
    # everything in one shot, 12 s
    "tour": (720, "", [(90, "WALK"), (210, "hold Forward 7.0"), (330, "hold Sprint 3.2"), (420, "look 70 0 0.7"), (522, "look -110 0 1.0"), (630, "look 0 0")]),
    # what he holds: at rest, walking, sprinting, and one full swing in the air; then blows on a tree
    "tool": (175, "press Pickaxe; wait 0.6", [(20, "stick 0 0.5 0.7"), (62, "hold Forward 1.0; hold Sprint 1.0"), (140, "hold Fire 0.3")]),
    "chop": (66, "near nature/oak 1.9; wait 0.4; press Pickaxe; wait 0.6", [(4, "hold Fire 0.9")]),
    "carbine": (130, "give AssaultRifle Rare 1; ammo 90; press Slot1; wait 0.8", [(20, "stick 0 0.5 0.7"), (62, "hold Forward 0.9; hold Sprint 0.9")]),
    "strafe": (170, "", [(12, "hold Left 1.0"), (72, "hold Right 1.1")]),
}
SIDE = "orbit 90 -6 4.2 0.95"
VIEW = {"sprint_start": "orbit 90 -4 2.6 1.05"}
def strip(text, w, path):
    from PIL import Image, ImageDraw, ImageFont
    im = Image.new("RGB", (w, 28), (16, 22, 38)); ImageDraw.Draw(im).text((10, 6), text, fill=(235, 228, 208), font=ImageFont.load_default(14)); im.save(path)
def scripted(text, most):
    """a script of the game -> (commands before the film, commands and frames of the film)"""
    lines = text.splitlines(); mark = next((i for i, l in enumerate(lines) if l.strip().lower() == "# film"), None)
    cut = lambda ls: [c.strip() for l in ls for c in l.split("#")[0].split(";") if c.strip()]
    if mark is not None: before, rest = cut(lines[:mark]), cut(lines[mark:])
    else:
        c = cut(lines); at = next((i for i, x in enumerate(c) if x.split()[0] == "play"), -1); before, rest = c[:at + 1], c[at + 1:]
    if not before: raise ValueError('nothing before the film: it needs a "play" command')
    film, n, due = [], 0, 0.0
    for c in rest:
        w = c.split()
        if w[0] in ("quit", "shot"): continue       # the film takes its own pictures
        if w[0] != "wait": film.append(c); continue
        due += float(w[1]) * 60 if len(w) > 1 else 0
        while due >= 1 - 1e-6 and n < most: film.append(f"shot script_own_{n:04d}"); n += 1; due -= 1
        if n >= most: break
    return before, film + [f"shot script_own_{k:04d}" for k in range(n, most)]
def key_of(app):
    """the source key of a program: beside it, or in the folder it is linked from (tools/mac.sh)"""
    for p in app.parent.glob("*/" + app.name):
        k = p.with_name(p.name + ".key")
        if k.exists() and app.exists() and p.samefile(app): return k.read_text().strip()
    k = pathlib.Path(str(app) + ".key"); return k.read_text().strip() if k.exists() and app.exists() and k.stat().st_mtime >= app.stat().st_mtime - 60 else ""
def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); a.add_argument("clips", nargs="*"); a.add_argument("--round", default="r01"); a.add_argument("--size", default="1280x720"); a.add_argument("--seed", default="7"); a.add_argument("--list", action="store_true"); a.add_argument("--script", help="film this script file"); a.add_argument("--frames", type=int, default=300, help="with --script: how many frames, 60 a second (default 300)"); a.add_argument("--tree", default="good", choices=("good", "live")); a.add_argument("--walk", default="stick 0 0.5 2", help="script command that walks for 2 s"); a.add_argument("--cam", default="both", choices=("both", "side", "game")); a.add_argument("--home", help="game folder with the cached assets (default: shots/pal_app/home of the tree)"); a.add_argument("--limit", type=int, default=600, help="stop the game after this many seconds"); a.add_argument("--check", action="store_true", help="only the first frame of each clip"); a.add_argument("--stamp", default="", help="source of the built game, when you know it and the verified copy has moved on since"); a.add_argument("--give", default="", help="extra script commands, e.g. 'give AssaultRifle Epic 1; press Slot1; wait 1'"); o = a.parse_args()
    bad = [c for c in o.clips if c not in CLIPS]
    if o.script and o.clips: print("either clips or --script"); return 2
    if o.script:
        try: before, film = scripted(pathlib.Path(o.script).read_text(), 1 if o.check else max(o.frames, 1))
        except (OSError, ValueError) as e: print("script:", e); return 2
    elif o.list or bad or not o.clips: print("clips:", ", ".join(CLIPS)); return 2 if bad or not o.list else 0
    work = pathlib.Path(tempfile.gettempdir()) / "palisade-film"; out = ROOT / "shots/pal_character/film"; work.mkdir(parents=True, exist_ok=True); out.mkdir(parents=True, exist_ok=True)
    script = ["play ground"]; plan = []
    if o.script: script = before + film; plan = [("script", "own", sum(x.startswith("shot script_own_") for x in film))]
    for c in o.clips:
        n, pre, ev = CLIPS[c]; n = 1 if o.check else n; ev = [(f, x.replace("WALK", o.walk)) for f, x in ev]
        for cam in (("side", "game") if o.cam == "both" else (o.cam,)):
            script += [SETUP, o.give or "wait 0", pre or "wait 0", VIEW.get(c, SIDE) if cam == "side" else "orbit off", "wait 0.05"]; at = dict(ev)
            for f in range(n): script += ([at[f]] if f in at else []) + [f"shot {c}_{cam}_{f:04d}"]
            script.append("orbit off; wait 1.0"); plan.append((c, cam, n))
    (work / "film.pal").write_text("\n".join(script) + "\n")
    sys.path.insert(0, str(ROOT / "tools")); import pallib
    good = pathlib.Path(os.environ.get("PAL_GREEN", pathlib.Path.home() / "Library/Caches/Palisade-dev")) / "good"
    if o.tree == "live": good = ROOT
    app = good / "target/mac/pal_app"
    try:
        names = "find Cargo.toml Cargo.lock crates -type f \\( -name '*.rs' -o -name '*.toml' -o -name '*.metal' -o -name '*.lock' \\) -print0 | LC_ALL=C sort -z | xargs -0 shasum"
        key = subprocess.run(["bash", "-c", "{ printf '%s\\n' '-p pal_app'; " + names + "; } | shasum | cut -c1-40"], capture_output=True, text=True, cwd=good).stdout.strip(); had = key_of(app)
        if not app.exists(): print("no program: tools/mac.sh build -p pal_app in", good); return 2
        if had != key and not (o.stamp or o.tree == "live"): print("the program does not match its sources: tools/mac.sh build -p pal_app in", good); return 2
        built = app.stat().st_mtime; stamp = o.stamp or ((f"live tree, source {had[:8]}" + ("" if had == key else ", older than the tree now") if had else "live tree, source unknown") if o.tree == "live" else " ".join((good / "STAMP").read_text().split()))
        with pallib.gpu_slot(what=["film.py", *sys.argv[1:]]):      # a place in the queue for this Mac's GPU
          t0 = time.time(); r = subprocess.run(["/usr/bin/nice", "-n", "15", str(app), "--script", str(work / "film.pal"), "--seed", o.seed, "--size", o.size, "--mute", "--out", str(work)], capture_output=True, text=True, cwd=good, env={**os.environ, "RAYON_NUM_THREADS": "3", "PALISADE_HOME": o.home or str(good / "shots/pal_app/home")}, timeout=o.limit)
    except subprocess.TimeoutExpired: print(f"stopped the game after {o.limit} s"); return 1
    except TimeoutError as e: print(e); return 4
    (work / "film.log").write_text(r.stdout + r.stderr); print(f"game exit {r.returncode}, {time.time() - t0:.0f} s, log {work / 'film.log'}"); print("\n".join((r.stdout + r.stderr).splitlines()[-4:])[-900:])
    fmt = lambda x: time.strftime("%d %b %H:%M", time.localtime(x)); w = int(o.size.split("x")[0])
    for c, cam, n in plan:
        fr = [work / f"{c}_{cam}_{f:04d}.png" for f in range(n)]; new = sum(p.exists() and p.stat().st_mtime > t0 for p in fr)
        if new != n: print(f"MISSING {c} {cam}: {new} of {n} frames are new; no clip written"); continue
        if o.check: print(fr[0]); continue
        for tag, rate in (("", 60), ("_slow", 15)):
            cap = work / f"caption_{c}_{cam}{tag}.png"; strip(f"{o.round} {c} | {cam} camera | {'1x' if rate == 60 else 'quarter speed'} | {stamp} | built {fmt(built)} | filmed {fmt(t0)}", w, cap)
            f = out / f"{o.round}_{c}_{cam}{tag}.mp4"; e = subprocess.run([FFMPEG, "-y", "-loglevel", "error", "-framerate", str(rate), "-start_number", "0", "-i", str(work / f"{c}_{cam}_%04d.png"), "-i", str(cap), "-filter_complex", "[0][1]vstack", "-frames:v", str(n), "-c:v", "libx264", "-crf", "16", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-metadata", f"comment=in-engine, verified copy {stamp}", str(f)], capture_output=True, text=True); print(f if e.returncode == 0 else e.stderr[-400:])
    print("source:", stamp); return 0 if r.returncode == 0 else 1
if __name__ == "__main__": sys.exit(main())
