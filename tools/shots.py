#!/usr/bin/env python3
"""Golden-image regression. The app says which scenarios exist (--headless-shot list); tools/shots.txt holds seed and limits. Goldens: qa/golden/<name>.png (1280x832).
  tools/shots.sh                      capture all, compare, write shots/regression/sheet.png (golden | new | heat for each change)
  tools/shots.sh --only town,forest
  tools/shots.sh --accept [--only x]  make the last captures the goldens. LOOK at the sheet first.
  tools/shots.sh --compare-only       compare the existing captures again
Options: --size 1280x832, --no-build. Exit: 0 pass, 1 changed or crashed, 2 cannot run, 3 disk."""
import argparse, os, shutil, sys
import pallib as P, image_diff as D, stamp as T

OUT, GOLD = P.SHOTS, os.path.join(P.QA, "golden")


def scenarios():
    rows = {}
    with open(P.rp("tools", "shots.txt")) as f:
        for l in f:
            if l.strip() and not l.startswith("#"): n, seed, a, b, c, *_ = l.split(); rows[n] = (int(seed), dict(mean=float(a), changed=float(b), tile=float(c)))
    return rows


DEFAULT = (7, dict(mean=1.0, changed=2.0, tile=8.0))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--only", default=""); ap.add_argument("--size", default="1280x832")
    for f in ("--accept", "--compare-only", "--no-build"): ap.add_argument(f, action="store_true")
    a = ap.parse_args(); sc = scenarios(); only = [x for x in a.only.split(",") if x]; P.disk_guard()
    if not a.accept and not a.compare_only:
        if (why := P.app_ready()): P.fail(f"cannot capture yet: {why}"); sys.exit(2)
        if not a.no_build and (e := P.build_app()): P.fail(f"pal_app does not build:\n{e}"); sys.exit(2)
        code, out, _, _ = P.run(P.app_args("shot_list"), timeout=60, env=P.app_env()); have = [l.split()[0] for l in out.splitlines() if l.strip()]
        if code or not have: P.fail(f"the app did not list its scenarios (exit code {code})"); sys.exit(2)
        if lost := [n for n in sc if n not in have]: P.warn(f"in shots.txt but not in the app: {' '.join(lost)}")
        sc = {n: sc.get(n, DEFAULT) for n in have}
    names = only or list(sc)
    if bad := [n for n in names if n not in sc and not (a.accept or a.compare_only)]: P.fail(f"unknown scenario {bad}; have {' '.join(sc)}"); sys.exit(2)
    if a.accept or a.compare_only: sc = {**{n: DEFAULT for n in names}, **sc} if only else {**{f[:-4]: DEFAULT for f in (os.listdir(OUT) if os.path.isdir(OUT) else []) if f.endswith(".png") and f not in ("all.png", "sheet.png")}, **sc}; names = only or list(sc)
    os.makedirs(OUT, exist_ok=True); os.makedirs(GOLD, exist_ok=True); new = {n: os.path.join(OUT, n + ".png") for n in names}
    if a.accept or a.compare_only:              # old captures: they may belong to an older build
        now = T.live(); old = {n: w for n in names if os.path.exists(new[n]) and T.read(new[n]) and (w := T.problems(new[n], None, now))}
        if old: [P.fail(f"{n} is stale: {'; '.join(w)}") for n, w in old.items()]; P.info("capture again with tools/shots.sh"); sys.exit(1)
    if a.accept:
        have = [n for n in names if os.path.exists(new[n])]
        for n in have: shutil.copyfile(new[n], os.path.join(GOLD, n + ".png"))
        P.ok(f"accepted {len(have)} goldens: {' '.join(have)}") if have else P.fail("no captures to accept"); sys.exit(0 if have else 1)
    crashed = set()
    if not a.compare_only:
        for n in names:
            if os.path.exists(new[n]): os.remove(new[n])
        told = False
        for seed in sorted({sc[n][0] for n in names}):          # one start of the game, one place in the GPU queue, for all scenarios of a seed
            todo = [n for n in names if sc[n][0] == seed]
            while todo:
                with P.gpu_slot(): code, log, secs, to = P.run(["/usr/bin/nice", "-n", "15", *P.app_args("shot", scenario=",".join(todo), seed=seed, size=a.size, out=OUT if len(todo) > 1 else new[todo[0]])], timeout=60 + 30 * len(todo), env={"RAYON_NUM_THREADS": os.environ.get("RAYON_NUM_THREADS", "3"), **P.app_env()})      # gentle, like tools/gpu.sh
                told = told or P.unbaked(log); left = [n for n in todo if D.load(new[n]) is None]
                if not left: break
                # they run in order, so the first one without a picture is the culprit; the ones after it get another start
                n = left[0]; crashed.add(n); P.fail(f"{n}: " + ("timed out" if to else f"exit code {code}" if code else "no image")); [P.info(l) for l in log.splitlines()[-4:]]; todo = left[1:]
    cells, all_new, changed, fresh = [], [], [], []
    for n in names:
        im = D.load(new[n]) if n not in crashed and os.path.exists(new[n]) else None
        if im is None: continue
        g = D.load(os.path.join(GOLD, n + ".png")) if os.path.exists(os.path.join(GOLD, n + ".png")) else None
        if g is None: fresh.append(n); all_new.append((im, f"{n} (no golden)", False)); continue
        if g.size != im.size: changed.append(n); P.fail(f"{n}: size {im.size}, golden {g.size}"); all_new.append((im, n, True)); continue
        m, d = D.compare(g, im); v = D.verdict(m, sc[n][1]); all_new.append((im, n, bool(v)))
        (P.fail if v else P.ok)(f"{n}: " + (", ".join(v) if v else f"mean {m['mean']:.2f} changed {m['changed']:.1f}% tile {m['tile']:.1f}"))
        if v: changed.append(n); cells += [(g, f"{n}: golden", False), (im, f"{n}: new", True), (D.heat(im, d, m["at"]), f"{n}: {v[0]}", True)]
    if all_new: D.sheet(all_new, os.path.join(OUT, "all.png"), 5, 400); P.info(f"overview: {P.rel(OUT)}/all.png")
    diff = os.path.join(OUT, "sheet.png")
    if cells: D.sheet(cells, diff, 3, 640); P.info(f"changes:  {P.rel(diff)}")
    elif os.path.exists(diff): os.remove(diff)
    if fresh: P.warn(f"no golden for: {' '.join(fresh)}. Look at all.png, then --accept")
    P.head(f"FAILED: changed [{' '.join(changed)}] crashed [{' '.join(sorted(crashed))}]" if changed or crashed else "PASS")
    P.save_json(os.path.join(P.STATE, "shots.json"), dict(ran=len(names), changed=changed, crashed=sorted(crashed), no_golden=fresh))
    sys.exit(1 if changed or crashed else 0)


if __name__ == "__main__": main()
