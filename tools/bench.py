#!/usr/bin/env python3
"""Benchmark the release build of pal_app (opens the game window; leave it in front) and compare with qa/perf/baseline/<scenario>.json.
  tools/bench.sh                         all scenarios, 3 runs each, median, fail on >8% regression
  tools/bench.sh --scenario ground --runs 5     scenarios are listed in tools/app_cli.json
  tools/bench.sh --headless              no window: CPU cost only, kept apart from the windowed baselines
  tools/bench.sh --save                  store this result as the new baseline (say why in your report)
Options: --seconds 20, --seed 7, --threshold 8, --no-build, --force (measure or save on a noisy machine).
Results append to qa/perf/history.jsonl. Exit: 0 pass, 1 regression or crash, 2 cannot run, 3 disk."""
import argparse, contextlib, json, os, re, sys, time
import pallib as P, perf_compare as C


def noise():
    """Reasons why numbers taken now would not be trustworthy."""
    r = []
    if (b := P.cargo_busy()): r.append(f"{b} compiler processes running")
    if P.load1() > 4: r.append(f"load average {P.load1():.1f}")
    if P.thermal_limited(): r.append("CPU is thermally limited")
    if "AC Power" not in P.sh(["pmset", "-g", "batt"]): r.append("on battery")
    if re.search(r"lowpowermode\s+1", P.sh(["pmset", "-g"])): r.append("Low Power Mode")
    return r


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--scenario", action="append"); ap.add_argument("--runs", type=int, default=3); ap.add_argument("--seconds", type=int, default=20)
    ap.add_argument("--seed", type=int, default=7); ap.add_argument("--threshold", type=float, default=8.0)
    for f in ("--save", "--no-build", "--force", "--headless"): ap.add_argument(f, action="store_true")
    a = ap.parse_args(); P.disk_guard()
    if (why := P.app_ready()): P.fail(f"cannot benchmark yet: {why}"); sys.exit(2)
    if not a.headless and P.window_refused("bench.sh without --headless", use=True): sys.exit(2)
    if not a.no_build and (e := P.build_app()): P.fail(f"pal_app does not build:\n{e}"); sys.exit(2)
    n0 = noise()
    if n0: P.warn("noisy machine: " + "; ".join(n0) + ". Results are indicative only")
    if n0 and a.save and not a.force: P.fail("refusing to save a baseline from a noisy machine (--force overrides)"); sys.exit(2)
    bad = 0; mid = P.machine_id(); known = P.app_cli()["bench_scenarios"]
    if unk := [s for s in a.scenario or [] if s not in known]: P.fail(f"unknown scenario {unk}; have {' '.join(known)}"); sys.exit(2)
    for name in a.scenario or known:
        sc = name + ("-headless" if a.headless else "")
        P.head(f"bench {sc}: {a.runs} x {a.seconds} s"); runs = []
        for i in range(a.runs):
            cmd = P.app_args("bench", seed=a.seed, seconds=a.seconds) + known[name] + (["--headless"] if a.headless else [])
            with contextlib.nullcontext() if a.headless else P.gpu_slot(wait=7200, last=True): code, log, secs, to = P.run(cmd, timeout=a.seconds * 3 + 240, env=P.app_env()); d = P.last_json(log); P.unbaked(log)
            if to or code != 0 or d is None:
                P.fail(f"run {i + 1}: " + ("timed out" if to else f"exit code {code}" if code else "printed no JSON")); [P.info(l) for l in log.splitlines()[-6:]]; break
            runs.append(C.canon(d.get("metrics", d)))
            P.info(f"run {i + 1}: " + "  ".join(f"{k} {C.fmt(v)}" for k, v in runs[-1].items() if k in ("frame.p50", "frame.p95", "frame.p99", "cpu.mean", "cpu.p50", "gpu.mean", "gpu.p50")))
        if len(runs) < a.runs: bad += 1; continue
        med = C.median(runs); bp = os.path.join(P.QA, "perf", "baseline", sc + ".json"); base = P.load_json(bp)
        rec = dict(scenario=sc, when=time.strftime("%Y-%m-%d %H:%M"), machine=mid, seconds=a.seconds, seed=a.seed, runs=a.runs, noise=noise() or n0, metrics=med)
        os.makedirs(os.path.join(P.QA, "perf"), exist_ok=True)
        with open(os.path.join(P.QA, "perf", "history.jsonl"), "a") as f: f.write(json.dumps(rec) + "\n")
        if base and (base["machine"] != mid or base["seconds"] != a.seconds or base["seed"] != a.seed):
            P.warn(f"baseline is from {base['machine']}, {base['seconds']} s, seed {base['seed']}: not comparable, showing numbers only"); base = None
        bad += C.report(base and base["metrics"], med, a.threshold)
        if a.save: P.save_json(bp, rec); P.ok(f"baseline saved: {P.rel(bp)}")
        elif not P.load_json(bp): P.info("no baseline yet; run with --save on a quiet machine")
    P.head("FAILED" if bad else "PASS"); sys.exit(1 if bad else 0)


if __name__ == "__main__": main()
