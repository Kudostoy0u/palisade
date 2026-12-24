#!/usr/bin/env python3
"""Headless autoplay over many seeds, one process at a time, matches back to back, watched from outside.
  tools/soak.sh                          seeds 1.. for 30 minutes in total, up to 10 min each
  tools/soak.sh --seeds 4 --minutes 20 --limit 90
Per match it checks: exit code or signal, panics and errors in the log, hangs (no CPU use for --hang s), memory growth after
warm-up (physical footprint, which includes Metal memory), a memory cap, and frame spikes when the app prints a JSON summary.
Options: --first-seed 1, --leak-mb-min 8, --max-mb 3000, --spikes-per-min 6, --hang 45, --no-build.
Logs of failed matches are kept in target/tools/soak/. Summary: qa/perf/soak.json. Exit: 0 pass, 1 fail, 2 cannot run, 3 disk."""
import argparse, os, re, signal, statistics, subprocess, sys, time
import pallib as P

DIR = os.path.join(P.STATE, "soak")
BAD = re.compile(r"^\[\s*[\d.]+\] error|panicked at|fatal runtime error|stack overflow|Execution of the command buffer was aborted|failed assertion|\bNaN\b", re.I)


def slope(pts):
    """Robust growth in MB/min (Theil-Sen on thinned samples, so one level load does not look like a leak)."""
    pts = pts[::max(1, len(pts) // 60)]
    s = [(b[1] - a[1]) / (b[0] - a[0]) * 60 for i, a in enumerate(pts) for b in pts[i + 1:] if b[0] > a[0]]
    return statistics.median(s) if s else 0.0


def analyse(mem, a):
    """Reasons to fail from [(seconds, MB)]."""
    out = []
    if mem and max(m for _, m in mem) > a.max_mb: out.append(f"memory peak {max(m for _, m in mem):.0f} MB > {a.max_mb:.0f}")
    if not mem: return out, 0.0
    warm = [x for x in mem if x[0] > max(a.warmup, mem[-1][0] * .25)]
    if len(warm) < 8 or warm[-1][0] - warm[0][0] < a.warmup: return out, 0.0
    g = slope(warm); k = len(warm) // 4 or 1
    rise = statistics.median(m for _, m in warm[-k:]) - statistics.median(m for _, m in warm[:k])
    if g > a.leak_mb_min and rise > a.leak_floor: out.append(f"memory grows {g:.1f} MB/min (+{rise:.0f} MB after warm-up)")
    return out, g


def match(seed, minutes, a):
    return play(seed, minutes, a)      # headless matches draw nothing, so they do not take the GPU slot


def play(seed, minutes, a):
    lg = os.path.join(DIR, f"seed{seed}.log")
    t0 = time.time(); mem, why, cpu, cpu_t = [], [], -1, t0
    with open(lg, "w") as log:
        p = subprocess.Popen(P.app_args("soak", seed=seed, seconds=round(minutes * 60)), cwd=P.ROOT, stdout=log, stderr=subprocess.STDOUT, start_new_session=True, env={**os.environ, **P.app_env()})
        try:
            while p.poll() is None:
                time.sleep(a.poll); t = time.time() - t0; u = P.proc_usage(p.pid)
                if u and p.poll() is None:
                    if u[0] > 0: mem.append((t, u[0]))
                    if u[1] != cpu: cpu, cpu_t = u[1], time.time()
                    if u[0] > a.max_mb * 2: why.append(f"stopped: memory reached {u[0]:.0f} MB"); P.kill_group(p)
                if time.time() - cpu_t > a.hang: why.append(f"hang: no CPU use for {a.hang:.0f} s"); P.kill_group(p)
                elif t > minutes * 60 * 1.5 + a.grace: why.append(f"did not finish within {t / 60:.1f} min"); P.kill_group(p)
                if os.path.getsize(lg) > 200e6: why.append("log exceeded 200 MB"); P.kill_group(p)
                if P.free_gb() < P.DISK_MIN_GB: P.kill_group(p); P.disk_guard()
        except BaseException: P.kill_group(p); raise
    if p.returncode and not why: why.append(f"crashed: {signal.Signals(-p.returncode).name}" if p.returncode < 0 else f"exit code {p.returncode}")
    with open(lg, errors="replace") as f: text = f.read()
    hits = [l.strip()[:180] for l in text.splitlines() if BAD.search(l)]
    if hits: why.append(f"log: {hits[0]}" + (f" (+{len(hits) - 1} more)" if len(hits) > 1 else ""))
    m, g = analyse(mem, a); why += m
    d = P.last_json(text); mins = max((time.time() - t0) / 60, 1e-3); spikes = None
    if isinstance(d, dict):
        spikes = next((d[k] for k in ("spikes_over_33ms", "spikes") if isinstance(d.get(k), (int, float))), None)
        if spikes is not None and spikes / mins > a.spikes_per_min: (why.append if P.load1() < (os.cpu_count() or 8) else P.warn)(f"{spikes} frame spikes over 33 ms ({spikes / mins:.1f}/min)" + ("" if P.load1() < (os.cpu_count() or 8) else f": not judged, this Mac is busy (load {P.load1():.0f})"))
    r = dict(seed=seed, minutes=round((time.time() - t0) / 60, 2), peak_mb=round(max((x for _, x in mem), default=0)), growth_mb_min=round(g, 2), spikes=spikes, problems=why)
    (P.fail if why else P.ok)(f"seed {seed}: {r['minutes']} min, peak {r['peak_mb']} MB, growth {r['growth_mb_min']:+.1f} MB/min, spikes {spikes}" + "".join(f"\n         {w}" for w in why))
    if not why: os.remove(lg)
    return r


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--seeds", type=int, default=0, help="number of seeds, 0 = until the limit"); ap.add_argument("--no-build", action="store_true")
    for k, v in dict(first_seed=1, minutes=10, limit=30, leak_mb_min=8, max_mb=3000, spikes_per_min=6, hang=45, warmup=60, leak_floor=40, poll=1, grace=120).items():
        ap.add_argument("--" + k.replace("_", "-"), type=float, default=v, help=argparse.SUPPRESS if k in ("warmup", "leak_floor", "poll", "grace") else None)
    a = ap.parse_args(); P.disk_guard()
    if (why := P.app_ready()): P.fail(f"cannot soak yet: {why}"); sys.exit(2)
    if not a.no_build and (e := P.build_app()): P.fail(f"pal_app does not build:\n{e}"); sys.exit(2)
    os.makedirs(DIR, exist_ok=True); end = time.time() + a.limit * 60; res, seed = [], int(a.first_seed)
    P.head(f"soak: up to {a.minutes:g} min per match, {a.limit:g} min in total")
    try:
        while not a.seeds or len(res) < a.seeds:
            left = (end - time.time()) / 60
            if left < min(1, a.minutes) and res: break
            res.append(match(seed, min(a.minutes, max(left, .05)), a)); seed += 1
    except KeyboardInterrupt: P.warn("interrupted; the running match was stopped")
    bad = [r for r in res if r["problems"]]
    P.save_json(os.path.join(P.QA, "perf", "soak.json"), dict(when=time.strftime("%Y-%m-%d %H:%M"), matches=len(res), failed=len(bad), minutes=round(sum(r["minutes"] for r in res), 1), results=res))
    P.head(f"{len(bad)} of {len(res)} matches FAILED (logs: {P.rel(DIR)})" if bad else f"PASS: {len(res)} matches, {sum(r['minutes'] for r in res):.0f} min"); sys.exit(1 if bad or not res else 0)


if __name__ == "__main__": main()
