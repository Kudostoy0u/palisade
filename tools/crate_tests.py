#!/usr/bin/env python3
"""Which crates' tests are red in the promoted copy? Runs on the build box after a promotion and never blocks one.
  tools/crate_tests.sh [tree]            tests of every crate (default: the verified copy); 0 = all green, 1 = some red, 2 = could not run
  tools/crate_tests.sh --background      the same, detached; does nothing while another report is running. This is the call for green.sh after "green:"
Result: ~/Library/Caches/Palisade-dev/tests.json, shown by tools/status.sh with the owner of each crate. Not included: pal_qa (slow, own runs, qa/TESTPLAN.md), and everything that
exists only on macOS (pal_render, windows, CoreText, the audio device): the box is Linux."""
import argparse, fcntl, os, re, subprocess, sys, time
import pallib as P, manifest_check as M

GREEN = os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev"); OUT = os.path.join(GREEN, "tests.json"); SKIP = ("pal_qa", "pal_render")


def parse(log):
    """{crate: {"passed", "failed": [test names], "broken": first compile error or None}} from the output of cargo test --no-fail-fast."""
    r = {}; cur = None; get = lambda n: r.setdefault(n, dict(passed=0, failed=[], broken=None)); err = None
    for l in log.splitlines():
        if m := re.match(r"== crate (\w+)", l): cur = m[1]; get(cur); err = None
        elif cur and re.match(r"test .* \.\.\. FAILED", l): get(cur)["failed"].append(l[5:].split(" ... ")[0])
        elif cur and (m := re.match(r"test result: \w+\. (\d+) passed", l)): get(cur)["passed"] += int(m[1])
        elif l.startswith("error"): err = err or l[:160]
        if (m := re.search(r"could not compile `(\w+)`", l)): get(m[1])["broken"] = get(m[1])["broken"] or err or l[:160]
    return r


def lines(d):
    """What status.sh shows."""
    red = {n: c for n, c in d["crates"].items() if c["failed"] or c["broken"]}
    return [f"{n} ({M.owner(n)}): " + (f"does not build: {c['broken']}" if c["broken"] else f"{len(c['failed'])} red: {', '.join(c['failed'][:3])}{' ...' if len(c['failed']) > 3 else ''}") for n, c in sorted(red.items())]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("tree", nargs="?", default=os.path.join(GREEN, "good")); ap.add_argument("--background", action="store_true"); a = ap.parse_args()
    if a.background: subprocess.Popen([sys.executable, os.path.abspath(__file__), os.path.abspath(a.tree)], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True); return
    os.makedirs(GREEN, exist_ok=True); lock = open(OUT + ".lock", "w")
    try: fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError: P.info("a report is already running"); sys.exit(2)
    try:
        with open(os.path.join(a.tree, "STAMP")) as f: stamp = f.read().strip().splitlines()[0]
    except (OSError, IndexError): stamp = "no stamp"
    have = [n for n in sorted(os.listdir(os.path.join(a.tree, "crates"))) if os.path.exists(os.path.join(a.tree, "crates", n, "Cargo.toml")) and n not in SKIP]
    # crate by crate: one that does not build must not hide the others. Same target folder, so nothing is compiled twice.
    job = "rc=0; for c in " + " ".join(have) + "; do echo \"== crate $c\"; cargo test -p $c --no-fail-fast 2>&1 || rc=1; done; exit $rc"
    cmd = os.environ.get("PAL_TESTS_CMD"); code, log, secs, to = P.run(["bash", "-c", cmd] if cmd else [os.path.join(a.tree, "tools", "remote.sh"), "bash", "-c", job], timeout=5400, cwd=a.tree, env={"PAL_LANE": "crate_tests"})
    r = parse(log)
    if to or not r or set(have) - set(r): P.fail("the report could not run" + (" in time" if to else "")); [P.info(l) for l in log.splitlines()[-5:]]; sys.exit(2)
    d = dict(when=time.time(), stamp=stamp, minutes=round(secs / 60, 1), crates=r); P.save_json(OUT, d); bad = lines(d); [P.fail(l) for l in bad]
    P.head(f"{len(r) - len(bad)} of {len(r)} crates green, {sum(c['passed'] for c in r.values())} tests passed, {len(bad)} crates red ({d['minutes']} min; {stamp})"); sys.exit(1 if bad else 0)


if __name__ == "__main__": main()
