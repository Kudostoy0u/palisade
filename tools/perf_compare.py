#!/usr/bin/env python3
"""Compare benchmark JSON files. Fails (exit 1) when a gated metric is more than 8% worse than the baseline.
  perf_compare.py baseline.json new.json [new2.json ...] [--threshold 8] [--budgets-only]
Several new files are reduced to their per-metric median. Any nesting works: {"frame_ms": {"p50": ..}} and {"frame_p50_ms": ..}
both become frame.p50. Metrics that only exist on one side are listed, never compared. Exit 2: unreadable input."""
import argparse, json, re, statistics, sys
import pallib as P

STATS = ("p50", "p90", "p95", "p99", "mean", "avg", "median", "max", "min")
KINDS = [("gpu", r"gpu"), ("cpu", r"cpu"), ("frame", r"frame(?!s)|(?<![a-z])ms(?![a-z])"), ("tick", r"tick|sim|step|phase"), ("memory", r"rss|mem|footprint"),
         ("tris", r"tri"), ("draws", r"draw"), ("fps", r"fps"), ("scale", r"render_scale"), ("startup", r"startup|load|boot")]
HIGHER_IS_BETTER = ("fps", "scale")      # dynamic resolution hides a GPU regression: gpu_ms stays flat while render_scale drops
# canonical metric -> (absolute budget from DESIGN.md / qa/TESTPLAN.md, absolute change too small to matter)
BUDGET = {"frame.p95": 16.7, "gpu.mean": 11.0, "gpu.p50": 11.0, "cpu.mean": 6.0, "cpu.p50": 6.0, "tris.max": 3.5e6, "tris.mean": 3.5e6, "memory.max": 3000.0}
FLOOR = {"frame": 0.25, "gpu": 0.25, "cpu": 0.15, "tick": 0.1, "memory": 40.0, "tris": 2e4, "draws": 20, "fps": 1.0, "startup": 0.5, "scale": 0.02}
UNGATED = ("max", "min")                # single worst samples are noise; soak.sh watches spikes


def canon(d, prefix=""):
    """Flatten to {canonical name: number}."""
    out = {}
    for k, v in d.items():
        path = f"{prefix}.{k}" if prefix else str(k)
        if isinstance(v, dict): out.update(canon(v, path)); continue
        if isinstance(v, bool) or not isinstance(v, (int, float)): continue
        low = path.lower()
        stat = next((s for s in STATS if re.search(rf"(?<![a-z0-9]){s}(?![a-z0-9])", low)), None)
        stat = {"avg": "mean", "median": "p50"}.get(stat, stat)
        kind = next((n for n, rx in KINDS if re.search(rx, low)), None)
        if re.fullmatch(rf"({'|'.join(STATS)})(_ms)?", low): out[f"frame.{stat}"] = float(v); continue     # bare "p95" means the frame
        # keep the raw name for sub-metrics (per-pass times and so on) so that two of them never collide
        plain = re.fullmatch(rf"[a-z]*?({'|'.join(n for n, _ in KINDS)}|ms|rss|mem|footprint|tri|tris|draw|sim)?[a-z]*([._](ms|mb|{'|'.join(STATS)}))*", low)
        name = f"{kind}.{stat or 'mean'}" if kind and plain else low
        out[name if name not in out else low] = float(v)
    return out


def kind_of(name): return next((n for n, rx in KINDS if name.split(".")[0] == n or re.search(rx, name)), None)


def load(p):
    try:
        with open(p) as f: d = json.load(f)
    except (OSError, ValueError) as e: print(f"cannot read {p}: {e}", file=sys.stderr); sys.exit(2)
    if not isinstance(d, dict): print(f"{p}: expected a JSON object", file=sys.stderr); sys.exit(2)
    return canon(d.get("metrics", d))


def median(ds): return {k: statistics.median([d[k] for d in ds if k in d]) for k in dict.fromkeys(k for d in ds for k in d)}


def compare(base, new, threshold=8.0):
    """[(name, old, new, delta%, verdict)] with verdict in ok, REGRESSED, better, noise, info."""
    rows = []
    for k in [k for k in new if k in base]:
        kind, o, n = kind_of(k), base[k], new[k]
        if kind is None: continue
        d = 0.0 if o == n else (n - o) / abs(o) * 100 if o else float("inf")
        worse = -d if kind in HIGHER_IS_BETTER else d
        v = "ok"
        if kind != "memory" and k.split(".")[-1] in UNGATED or kind != "memory" and k.split("_")[-1] in UNGATED: v = "info"
        elif abs(worse) > threshold: v = "noise" if abs(n - o) < FLOOR.get(kind, 0) else ("REGRESSED" if worse > 0 else "better")
        rows.append((k, o, n, d, v))
    return rows


def fmt(x): return f"{x:,.0f}" if abs(x) >= 1000 else f"{x:.2f}"


def over_budget(new): return [(k, new[k], b) for k, b in BUDGET.items() if new.get(k, 0) > b]


def report(base, new, threshold=8.0):
    """Print the comparison. Returns the number of regressions."""
    bad = 0
    if base:
        for k, o, n, d, v in compare(base, new, threshold):
            line = f"{k:<22}{fmt(o):>12} -> {fmt(n):>12}  {d:+7.1f}%  {v}"
            (P.fail if v == "REGRESSED" else P.ok if v in ("ok", "better") else P.info)(line); bad += v == "REGRESSED"
        gone, came = sorted(set(base) - set(new)), sorted(set(new) - set(base))
        gated_gone = [k for k in gone if kind_of(k) and k.split(".")[-1] not in UNGATED]
        if gated_gone: P.fail(f"missing from the new run: {', '.join(gated_gone)}"); bad += len(gated_gone)
        if came: P.info(f"new metrics without a baseline: {', '.join(came[:8])}")
    else:
        for k, n in new.items(): P.info(f"{k:<22}{fmt(n):>12}")
    for k, n, b in over_budget(new): P.warn(f"over the DESIGN budget: {k} {fmt(n)} > {fmt(b)}")
    return bad


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("baseline"); ap.add_argument("new", nargs="*"); ap.add_argument("--threshold", type=float, default=8.0); ap.add_argument("--budgets-only", action="store_true")
    a = ap.parse_args()
    if a.budgets_only:
        o = over_budget(median([load(p) for p in [a.baseline, *a.new]]))
        for k, n, b in o: P.fail(f"{k} {fmt(n)} > {fmt(b)}")
        sys.exit(1 if o else 0)
    if not a.new: ap.error("give at least one new file")
    new = median([load(p) for p in a.new]); base = load(a.baseline)
    if not any(kind_of(k) for k in base if k in new): print("no comparable metrics", file=sys.stderr); sys.exit(2)
    sys.exit(1 if report(base, new, a.threshold) else 0)


if __name__ == "__main__": main()
