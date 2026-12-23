#!/usr/bin/env python3
"""Builds tools/asset_audit (a probe over every crate's register()) and judges its measurements.
  tools/asset_audit.sh                    all mesh groups
  tools/asset_audit.sh --only gear,props  features: gear props build character
  tools/asset_audit.sh --world            also generate the island twice: validity, determinism, time
  tools/asset_audit.sh --textures         also build the material arrays cold: time and layout
Options: --all (print every warning), --no-build (with --local). Full data: target/tools/assets.jsonl.
  tools/asset_audit.sh --local            build and run the probe on this machine (Linux only, the default there)
  tools/asset_audit.sh --judge-only       judge the last measurements again
FAIL: missing mesh, NaN, bad index/skin/material, inside-out parts, wrong winding, no colliders, blocked doorway, LOD disorder, 2x over budget.
      Hero meshes (`hero` in mesh_manifest.txt: held items, packs, glider, outfits) also FAIL when under the minimum, when they are a copy of another required mesh
      without a valid `alias` line, and, once the manifest switches it on, without their own texture set or a passing gate record.
A group nobody measured prints NOT MEASURED and is never counted as "0 missing".
warn: likely placeholders, outside the budget range, degenerate triangles, colliders larger than the mesh, slow register(). Exit: 0 pass, 1 fail, 2 cannot build."""
import argparse, datetime, glob, itertools, json, os, re, shutil, sys, time
import pallib as P

FEATURES = ["gear", "props", "build", "character"]; GROUPS = dict(gear=["gear"], props=["nature", "kit", "clutter"], build=["build"], character=["character"])
PREFIX = dict(gear="gear/", nature="nature/", kit="kit/", clutter="clutter/", build="build/", character="outfit/"); REGISTER_S = 4.0
KNOWN_PROSE = {"mesh_name", "gable_l", "gable_r"}


GATE = os.path.join(P.QA, "gate", "records.jsonl")


def manifest(): return read_manifest()[0]


def read_manifest(path=None):
    """({name: spec}, {copy: (original, owner, until)}, {rule: on}). Raises ValueError on a bad alias or rule line."""
    out, alias, rules = {}, {}, dict(textures=False, gate=False)
    with open(path or P.rp("tools", "mesh_manifest.txt")) as f:
        for l in f:
            if not l.strip() or l.startswith("#"): continue
            if l.startswith("alias "):
                m = re.fullmatch(r"alias (\S+) = (\S+) owner=(\S.*?) until=(\d{4}-\d\d-\d\d)", l.strip())
                if not m: raise ValueError(f"mesh_manifest.txt: '{l.strip()}' needs: alias <copy> = <original> owner=<department> until=<YYYY-MM-DD>")
                alias[m[1]] = (m[2], m[3], datetime.date.fromisoformat(m[4])); continue
            if l.startswith("rule "):
                _, k, v = l.split()
                if k not in rules or v not in ("on", "off"): raise ValueError(f"mesh_manifest.txt: '{l.strip()}' needs: rule textures|gate on|off")
                rules[k] = v == "on"; continue
            left, right = l.split("|"); pre, *names = left.split(); spec = {}
            for k in right.replace("*", "").split():
                k, _, v = k.partition("="); spec[k] = tuple(map(int, v.split("-"))) if "-" in v else int(v) if v else True
            opts = [m.split(",") for m in re.findall(r"\{([^}]*)\}", pre)]; tpl = re.sub(r"\{[^}]*\}", "{}", pre)
            for o in itertools.product(*opts):
                for n in names: out[tpl.format(*o) + n] = spec
    if bad := [x for a, (b, _, _) in alias.items() for x in (a, b) if x not in out]: raise ValueError(f"mesh_manifest.txt: alias names unknown meshes: {' '.join(bad)}")
    return out, alias, rules


def copies(meshes, man, alias, today=None):
    """{mesh: (failures, warnings)} for required meshes that have exactly the shape of an earlier required mesh."""
    today = today or datetime.date.today(); same, out = {}, {}
    for n in man:                                   # manifest order: the first name counts as the original
        if n in meshes and meshes[n].get("geo"): same.setdefault(meshes[n]["geo"], []).append(n)
    for ns in same.values():
        for n in ns[1:]:
            if not (man[n].get("hero") or man[ns[0]].get("hero")): continue
            to, owner, until = alias.get(n, (None, None, None))
            if to not in ns: out[n] = ([f"same geometry as {ns[0]}, and no alias line in mesh_manifest.txt allows it"], [])
            elif today > until: out[n] = ([f"alias of {to} expired on {until} ({owner})"], [])
            else: out[n] = ([], [f"alias of {to} until {until} ({owner}): still to be made"])
    for n, (to, owner, _) in alias.items():
        if n in meshes and to in meshes and meshes[n].get("geo") != meshes[to].get("geo"): out.setdefault(n, ([], []))[1].append(f"is no longer a copy of {to}: remove its alias line ({owner})")
    return out


def gate_records(path=None, root=P.ROOT):
    """{mesh: last record}. One JSON object per line, written by the Art director:
    {"item":"gear/pickaxe","verdict":"PASS","by":"Art direction","when":"2026-12-24","captures":"shots/gate/pickaxe/r03_*"}; optional "geo" ties it to one shape."""
    out = {}; path = path or GATE
    if not os.path.exists(path): return out
    with open(path) as f:
        for i, l in enumerate(f, 1):
            if not l.strip(): continue
            try: r = json.loads(l); out[r["item"]] = r
            except (ValueError, KeyError, TypeError): raise ValueError(f"{path}:{i} is not a gate record") from None
    for r in out.values(): r["found"] = bool(r.get("captures")) and bool(glob.glob(os.path.join(root, r["captures"])))
    return out


def judge_hero(m, rules, gates):
    F = []
    if rules["textures"] and not m.get("texset"): F.append("no texture set of its own")
    if rules["gate"]:
        r = gates.get(m["mesh"])
        if not r or r.get("verdict") != "PASS" or not r.get("by"): F.append("no passing gate record" + (f" (last verdict: {r.get('verdict')})" if r else ""))
        elif not r["found"]: F.append(f"gate record names captures that do not exist: {r.get('captures')}")
        elif r.get("geo") and r["geo"] != m.get("geo"): F.append(f"changed since it passed the gate on {r.get('when', '?')}")
    return F


def design_drift(man):
    """Names present in only one of DESIGN.md and the manifest."""
    with open(P.rp("docs", "DESIGN.md")) as f: s = f.read()
    m = re.search(r"^## Mesh names(.*?)(?=^## )", s, re.M | re.S)
    if not m: return ["DESIGN.md has no 'Mesh names' section"]
    text = re.sub(r"(\w+_)(\w)\.\.(\w)\b", lambda k: " ".join(k[1] + chr(c) for c in range(ord(k[2]), ord(k[3]) + 1)), m[1]); words = set(re.findall(r"[a-z][a-z0-9_]*", text))
    base = {n.split("/")[-1] for n in man if not n.startswith(("outfit/", "build/", "gear/"))} | {n[5:] for n in man if n.startswith("gear/")}
    with open(P.rp("crates", "pal_core", "src", "game.rs")) as f: words |= set(re.findall(r'"gear/(\w+)"', f.read()))
    return [f"in the manifest, not in DESIGN.md: {x}" for x in sorted(base - words)] + [f"in DESIGN.md, not in the manifest: {x}" for x in sorted(w for w in words - base - KNOWN_PROSE if "_" in w and not w.startswith(("pal_", "world_", "splat_")))]


def judge(m, spec):
    """(failures, warnings) for one measured mesh."""
    F, W, t = [], [], m["tris"]; tot = lambda k: sum(m[k])
    for k, what in (("nonfinite", "NaN/inf vertices"), ("bad_index", "indices out of range"), ("bad_mat", "invalid material ids"), ("bad_skin", "bad bone weights"), ("zero_normal", "zero-length normals")):
        if tot(k): F.append(f"{tot(k)} {what}")
    if m["bad_shapes"]: F.append(f"{m['bad_shapes']} invalid colliders")
    if not t or not t[0]: return F + ["empty mesh"], W
    if m["facing"][0]:
        r = m["flipped"][0] / m["facing"][0] * 100; (F if r > 5 else W).append(f"{r:.1f}% of triangles wound against their normals") if r > .5 else None
    r = m["inside_out"] / t[0] * 100
    if r > .5: (F if r > 10 else W).append(f"{r:.0f}% of triangles in inside-out parts")
    r = tot("degenerate") / sum(t) * 100
    if r > 1: (F if r > 15 else W).append(f"{r:.1f}% degenerate triangles")
    if any(b > a for a, b in zip(t, t[1:])): F.append(f"LOD triangles not decreasing {t}")
    if any(b <= a for a, b in zip(m["lod_dist"], m["lod_dist"][1:])): F.append(f"LOD distances not increasing {m['lod_dist']}")
    if len(t) > 1 and t[1] > t[0] * .8 and t[0] > 300: W.append(f"LOD1 saves little ({t[0]} -> {t[1]})")
    if len(t) == 1 and t[0] > 600: W.append(f"{t[0]} triangles and no LODs")
    if m["shape_excess"] is not None and m["shape_excess"] > .35: W.append(f"collider reaches {m['shape_excess']:.2f} m outside the mesh")
    if m["shapes"] > 48: W.append(f"{m['shapes']} colliders")
    if spec:
        lo, hi = spec.get("tris", (0, 10 ** 9))
        if t[0] > hi: (F if t[0] > hi * 2 else W).append(f"{t[0]} triangles > {hi}")
        elif t[0] < lo: (F if spec.get("hero") else W).append(f"{t[0]} triangles < {lo}" + ("" if spec.get("hero") else ": too simple?"))
        if "lod1" in spec and len(t) > 1 and t[1] > spec["lod1"] * 1.1: W.append(f"LOD1 {t[1]} > {spec['lod1']}")
        if "last" in spec and t[-1] > spec["last"] * 1.1: W.append(f"last LOD {t[-1]} > {spec['last']}")
        if spec.get("solid") and not m["shapes"]: F.append("no colliders")
        if spec.get("walk") and m["shapes"] and not m["passable"]: F.append("a player does not fit through the opening")
        if spec.get("skin") and not m["skinned"]: F.append("not skinned")
    return F, W


def build(feats):
    """Compile the probe, dropping crates that do not build right now. Returns (features built, {feature: reason})."""
    d = P.rp("tools", "asset_audit"); shutil.copyfile(P.rp("Cargo.lock"), os.path.join(d, "Cargo.lock")); broken = {}; feats = list(feats)
    while True:
        code, out, secs, to = P.run(["cargo", "build", "--offline", "--manifest-path", os.path.join(d, "Cargo.toml"), "--features", ",".join(feats), "--message-format", "short"], timeout=1800, env={"CARGO_TARGET_DIR": P.rp("target")})
        if code == 0: return feats, broken
        bad = {c for c in re.findall(r"could not compile `pal_(\w+)`", out)} & set(feats); err = [l for l in out.splitlines() if re.search(r"\berror\b", l)]
        if to or not bad: P.fail("the probe does not build:"); [P.info(e) for e in (err or out.splitlines())[:8]]; return None, broken
        for b in bad: feats.remove(b); broken[b] = next((e for e in err if f"pal_{b}/" in e), err[0] if err else "does not compile")
        if not feats: return feats, broken


def measure(a, want):
    """Build and run the probe on this machine. Returns ([row], [problem])."""
    feats, broken = want + ["world"] * a.world + ["textures"] * a.textures, {}
    if not a.no_build:
        P.head("asset audit: building the probe"); feats, broken = build(feats)
        if feats is None: return [], ["the probe does not build"]
    bad = [f"pal_{b} does not compile, skipped: {e}" for b, e in broken.items()]
    if not feats: return [], bad
    code, out, secs, to = P.run([P.rp("target", "debug", "asset_audit"), *(["--world"] if a.world else []), *(["--textures"] if a.textures else []), "--seed", str(a.seed)], timeout=900)
    rows = []
    for l in out.splitlines():
        try: rows.append(json.loads(l))
        except ValueError: pass
    if to or code: bad.append("the probe " + ("timed out" if to else f"exited with {code}") + ": " + " / ".join(out.splitlines()[-3:]))
    return rows, bad


BACK = os.path.join("shots", "tools", "audit_rows.jsonl")          # remote.sh only brings files under shots/ home


def measure_remote(a, want):
    """The same on the build box. Exit 2 when it cannot run: old data must not look like a new measurement."""
    P.head("asset audit: measuring on the build box"); back = P.rp(BACK)
    if os.path.exists(back): os.remove(back)
    code, out, secs, to = P.run([P.rp("tools", "remote.sh"), "python3", "tools/asset_audit.py", "--local", "--rows", BACK, "--only", ",".join(want), "--seed", str(a.seed), *(["--world"] if a.world else []), *(["--textures"] if a.textures else [])], timeout=3600, env={"PAL_LANE": "audit"})
    if not os.path.exists(back):
        P.fail("NOT MEASURED: " + ("the build box is not running, tell the Director" if code == 3 else "timed out" if to else f"no data came back (exit code {code})")); [P.info(x) for x in out.splitlines()[-6:]]; sys.exit(2)
    with open(back) as f: rows = [json.loads(l) for l in f if l.strip()]
    return [r for r in rows if "problem" not in r], [r["problem"] for r in rows if "problem" in r]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("--only", default=",".join(FEATURES)); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--rows", help=argparse.SUPPRESS)
    for f in ("--world", "--textures", "--all", "--no-build", "--local", "--judge-only"): ap.add_argument(f, action="store_true")
    a = ap.parse_args(); P.disk_guard(); want = [x for x in a.only.split(",") if x]; data = os.path.join(P.STATE, "assets.jsonl")
    if a.local and sys.platform == "darwin": P.fail("--local compiles, and no Rust compiles on this Mac; leave it out"); sys.exit(2)
    if bad := [x for x in want if x not in FEATURES]: P.fail(f"unknown group {bad}; have {' '.join(FEATURES)}"); sys.exit(2)
    if a.world and set(want) != set(FEATURES): P.warn("--world with only some groups: the island will miss meshes")
    if a.rows:
        rows, bad = measure(a, want); os.makedirs(os.path.dirname(a.rows) or ".", exist_ok=True)
        with open(a.rows, "w") as f: f.writelines(json.dumps(r) + "\n" for r in rows + [dict(problem=b) for b in bad])
        return
    try: man, alias, rules = read_manifest(); gates = gate_records()
    except ValueError as e: P.fail(str(e)); sys.exit(2)
    if a.judge_only:
        if not os.path.exists(data): P.fail("NOT MEASURED: there are no measurements yet"); sys.exit(2)
        with open(data) as f: rows, bad = [json.loads(l) for l in f if l.strip()], []
        P.info(f"measured {(time.time() - os.path.getmtime(data)) / 60:.0f} minutes ago")
    else:
        rows, bad = (measure if a.local or sys.platform != "darwin" else measure_remote)(a, want)
        os.makedirs(P.STATE, exist_ok=True)
        with open(data, "w") as f: f.writelines(json.dumps(r) + "\n" for r in rows)
    sys.exit(report(rows, bad, man, alias, rules, gates, want, a.all, os.path.getmtime(data)))


def report(rows, bad, man, alias, rules, gates, want, every, when):
    """Print the verdicts, save the summary, return the exit code."""
    for b in bad: P.fail(b)
    fails = len(bad); warns = missing = 0; meshes = {r["mesh"]: r for r in rows if "mesh" in r}
    seen = {r["group"] for r in rows if "seconds" in r and "group" in r}; unmeasured = [g for g in PREFIX if g not in seen]; twin = copies(meshes, man, alias)
    for g in unmeasured:
        asked = any(g in GROUPS[f] for f in want); fails += asked; (P.fail if asked else P.warn)(f"{g}: NOT MEASURED, {sum(n.startswith(PREFIX[g]) for n in man)} required meshes unknown")
    for r in rows:
        if "error" in r: P.fail(r["error"]); fails += 1
    for g in [r for r in rows if "seconds" in r and "group" in r]:
        need = [n for n in man if n.startswith(PREFIX[g["group"]])]; gone = [n for n in need if n not in meshes]; mine = [m for m in meshes.values() if m["group"] == g["group"]]
        P.head(f"{g['group']}: {g['meshes']} meshes, {sum(sum(m['tris']) for m in mine) / 1e6:.2f} M tris in all LODs, {g['mb']:.1f} MB, register {g['seconds']:.2f} s"); lines = []
        if g["panic"]: P.fail(f"register() panicked: {g['panic']}"); fails += 1
        if g["seconds"] > REGISTER_S: P.warn(f"register() takes {g['seconds']:.1f} s, budget {REGISTER_S:.0f} s"); warns += 1
        if not g["meshes"]: P.warn(f"nothing registered yet (stub): {len(need)} meshes to go"); missing += len(need); continue
        if gone: P.fail(f"{len(gone)} of {len(need)} required meshes missing: {' '.join(gone[:14])}{' ...' if len(gone) > 14 else ''}"); fails += 1; missing += len(gone)
        for m in mine:
            F, W = judge(m, man.get(m["mesh"])); f2, w2 = twin.get(m["mesh"], ([], [])); F += f2; W += w2
            if man.get(m["mesh"], {}).get("hero"): F += judge_hero(m, rules, gates)
            fails += len(F); warns += len(W); lines += [(0, f"{m['mesh']}: {x}") for x in F] + [(1, f"{m['mesh']}: {x}") for x in W]
        twins = {}
        for m in mine: twins.setdefault((m["verts"][0], m["tris"][0]) if m["tris"] else None, []).append(m["mesh"])
        for k, ns in twins.items():          # kit and build panels legitimately share topology between styles
            if k and len(ns) >= 5 and k[1] < 400 and g["group"] not in ("kit", "build"): warns += 1; P.warn(f"{len(ns)} meshes have the same {k[1]} triangles, probably placeholders: {' '.join(ns[:9])}{' ...' if len(ns) > 9 else ''}")
        lines.sort(key=lambda x: x[0]); nw = 0
        for s, x in lines:
            if s == 0: P.fail(x)
            elif every or nw < 8: P.warn(x); nw += 1
        if (rest := sum(s for s, _ in lines) - nw): P.info(f"... {rest} more warnings (--all)")
        if not lines and not gone and all(len(v) < 5 for v in twins.values()): P.ok("all checks pass")
        extra = [m["mesh"] for m in mine if m["mesh"] not in man and not m["mesh"].startswith("build/")]
        if extra: P.info(f"{len(extra)} meshes beyond the manifest: {' '.join(extra[:8])}")
    for w in [r for r in rows if "world" in r]:
        P.head("island")
        if "panic" in w: P.fail(f"generate({w['world']}) panicked: {w['panic']}"); fails += 1; continue
        P.info(f"seed {w['world']}: {w['seconds']:.1f} s, {w['objects']} objects ({w['solid']} solid, {w['meshes_used']} different, {w['mtris_lod0']} M tris at LOD0), {w['loot']} loot spots, {w['pois']} places")
        for bad, s in ((w["invalid"], f"{w['invalid']} invalid transforms, mesh ids or heights"), (not w["deterministic"], "two runs with the same seed differ")): (P.fail(s), None) if bad else None; fails += bool(bad)
        for bad, s in ((w["loot_below_ground"], "loot spots more than 0.5 m below the terrain (fine only inside cellars)"), (w["loot_below_sea"], "loot spots below sea level"), (w["outside"], "objects outside the world")):
            if bad: P.warn(f"{bad} {s}"); warns += 1
    for t in [r for r in rows if "textures" in r]:
        P.head("materials")
        if "panic" in t: P.fail(f"build_materials panicked: {t['panic']}"); fails += 1; continue
        P.info(f"{t['layers']} layers, {t['size']} px, {t['mips']} mips, {t['mb']:.0f} MB, cold build {t['seconds']:.1f} s")
        if t["layers"] != t["want_layers"] or not t["size_ok"]: P.fail(f"layout is wrong: want {t['want_layers']} layers, sizes ok: {t['size_ok']}"); fails += 1
    for d in design_drift(man)[:8]: P.warn(d); warns += 1
    P.save_json(os.path.join(P.STATE, "assets.json"), dict(when=when, not_measured=unmeasured, meshes=len(meshes), missing=missing, fail=fails, warn=warns, groups={r["group"]: r["seconds"] for r in rows if "group" in r and "seconds" in r}))
    P.head(f"{'FAILED' if fails else 'PASS'}: {len(meshes)} meshes, {missing} missing" + (f" in the measured groups, NOT MEASURED: {' '.join(unmeasured)}" if unmeasured else "") + f", {fails} failures, {warns} warnings"); return 1 if fails else 0


if __name__ == "__main__": main()
