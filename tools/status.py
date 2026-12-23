#!/usr/bin/env python3
"""One-screen studio status from files and stamps; starts no compiler, so it is free to run at any time.
  tools/status.sh          build/test columns show the last tools/check.sh run ("stale" = the code changed since)
  tools/status.sh --json"""
import argparse, json, os, time
import pallib as P, static_checks as S, inbox as I


def bugs():
    rows = []
    try:
        with open(P.rp("qa", "BUGS.md")) as f:
            for l in f:
                c = [x.strip() for x in l.strip().strip("|").split("|")]
                if len(c) >= 6 and c[1].upper() in ("S1", "S2", "S3"): rows.append(c)
    except OSError: pass
    return [r for r in rows if not any(w in r[-1].lower() for w in ("fixed", "closed", "verified", "wontfix", "done"))]


def ago(t):
    s = time.time() - t
    return f"{s / 60:.0f}m" if s < 5400 else f"{s / 3600:.0f}h" if s < 172800 else f"{s / 86400:.0f}d"


def collect():
    cr, rows, memo = P.crates(), [], {}
    for n in P.topo(cr):
        d = cr[n]["dir"]; st = P.load_json(os.path.join(P.STATE, "check", n + ".json")); lines = tests = 0; new = 0
        for f in P.source_files(d):
            if f.endswith(".rs"):
                with open(f, errors="replace") as fh: t = fh.read()
                lines += t.count("\n") + 1; tests += t.count("#[test]"); new = max(new, os.path.getmtime(f))
        todo, noop = S.stubs(d)
        rows.append(dict(crate=n, lines=lines, tests=tests, todo=todo, noop=len(noop), edited=new, check=st, fresh=bool(st) and st["hash"] == P.fingerprint(n, cr, memo)))
    b = bugs()
    try: deaf = I.unread(); deaf = None if deaf is None else [I.line(*x) for x in deaf]
    except (OSError, ValueError, KeyError, TypeError) as e: deaf = [f"cannot read the transcripts: {type(e).__name__}"]      # a changed file format must not break the status
    return dict(unread=deaf, crates=rows, bugs={s: [f"{r[0]} {r[2]}: {r[3]}" for r in b if r[1].upper() == s] for s in ("S1", "S2", "S3")}, disk_gb=round(P.free_gb(), 1), compilers=P.cargo_busy(), load=round(P.load1(), 1),
                app=P.app_ready(), soak=P.load_json(os.path.join(P.QA, "perf", "soak.json")), shots=P.load_json(os.path.join(P.STATE, "shots.json")), assets=P.load_json(os.path.join(P.STATE, "assets.json")),
                baselines=len([f for f in os.listdir(os.path.join(P.QA, "perf", "baseline"))]) if os.path.isdir(os.path.join(P.QA, "perf", "baseline")) else 0)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("--json", action="store_true"); a = ap.parse_args(); s = collect()
    if a.json: return print(json.dumps(s, indent=1))
    mark = lambda v: P.col("ok  ", "green") if v else (P.col("-   ", "dim") if v is None else P.col("FAIL", "red"))
    print(P.col(f"PALISADE  {time.strftime('%a %H:%M')}   disk {s['disk_gb']} GB free   load {s['load']}   compilers {s['compilers']}", "bold"))
    print(P.col(f"{'crate':<15}{'lines':>7}{'tests':>6}{'stubs':>6}  build test clippy  checked", "dim"))
    for r in s["crates"]:
        c = r["check"] or {}; st = r["todo"] + r["noop"]
        when = "never" if not c else ago(c["when"]) + ("" if r["fresh"] else P.col(" stale", "yellow"))
        print(f"{r['crate']:<15}{r['lines']:>7}{r['tests']:>6}" + (P.col(f"{st:>6}", "yellow") if st else f"{'':>6}") + f"  {mark(c.get('build'))}  {mark(c.get('test'))} {mark(c.get('clippy'))}   {when}" + (f", {c['warnings']} warnings" if c.get("warnings") else ""))
    t = s["crates"]; print(P.col(f"{'total':<15}{sum(r['lines'] for r in t):>7}{sum(r['tests'] for r in t):>6}{sum(r['todo'] + r['noop'] for r in t):>6}", "dim"))
    n = {k: len(v) for k, v in s["bugs"].items()}
    print(f"open bugs  S1 {n['S1']}  S2 {n['S2']}  S3 {n['S3']}" + "".join(f"\n  {P.col(x, 'red')}" for x in s["bugs"]["S1"][:5]))
    print("app        " + (s["app"] or "drivable by the tools"))
    h, q = P.gpu_queue(); line = lambda x: f"{x['what'][:110]} (process {x['pid']}, {(time.time() - x['since']) / 60:.0f} min{', promotion' if x.get('front') else ''})"
    print("GPU slot   " + (line(h) if h else "free") + "".join(f"\n  waiting  {line(x)}" for x in q))
    if s["unread"] is None: print("messages   NOT MEASURED: no transcript of this session")
    else: print("messages   " + ("every lead has read its messages of more than 5 min ago" if not s["unread"] else P.col(f"{len(s['unread'])} not reading for more than 5 min", "red")) + "".join(f"\n  {P.col(x, 'red')}" for x in s["unread"]))
    if s["assets"]: x = s["assets"]; print(f"assets     {x['meshes']} meshes, {x['missing']} missing{' in the measured groups' if x.get('not_measured') else ''}, {x['fail']} failing, {x['warn']} warnings ({ago(x['when'])} ago)" + (f"; NOT MEASURED: {' '.join(x['not_measured'])}" if x.get('not_measured') else ""))
    if s["shots"]: x = s["shots"]; print(f"shots      {x['ran']} scenes, {len(x['changed'])} changed, {len(x['crashed'])} crashed, {len(x['no_golden'])} without golden")
    if s["soak"]: x = s["soak"]; print(f"soak       {x['matches']} matches, {x['failed']} failed, {x['minutes']} min ({x['when']})")
    print(f"perf       {s['baselines']} baselines" + ("" if s["baselines"] else " (none until pal_app runs)"))
    if s["disk_gb"] < P.DISK_MIN_GB: P.fail("DISK BELOW THE 4 GB FLOOR: stop and report")


if __name__ == "__main__": main()
