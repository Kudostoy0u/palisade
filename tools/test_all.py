#!/usr/bin/env python3
"""ON THE BUILD BOX: the tests of many crates side by side, for a release. Called by crates/pal_app/scripts/gate_tests.py; same tests and same output as `cargo test -p X` crate after crate.
  test_all.py [--jobs N] [--built FILE=TEXT] [--keep] '{"crate": "pal_x", "args": ["--release"], "after": ["--skip", "slow"], "first": "command"}' ...
1. Compiles every crate as `cargo test -p X ARGS` does, examples included; dev and release at the same time, because cargo locks each of the two on its own.
2. Runs all test programs side by side, N at once, each in the folder of its crate as cargo does; doc tests through cargo. `first` runs once before any test: other crates may use what it makes (pal_world's step bakes the meshes that pal_sim, pal_ai and
   pal_vehicle load too).
3. Prints each crate in one piece: == crate X, the output of its programs, == red X if one failed, == done X SECONDS s. A crate that never got there has no `done` line, and the gate counts that as not run.
--keep: a crate whose tests nothing has touched since a green run (tools/kept.py says what counts) is neither compiled nor run: its stored output stands in its place, with a line `== kept`. Without it everything runs. Green crates
are stored in both cases, so after a full run a second one with --keep costs only what changed.
FILE gets TEXT when everything is compiled: the clock tests wait for that. Exit 1 when anything is red."""
import argparse, concurrent.futures, json, os, subprocess, sys, threading, time
import kept as K

ROOT = os.getcwd(); LIMIT = 2400      # seconds for one test program; remote.sh ends the whole job after an hour
SAY = threading.Lock()


def run(cmd, cwd=ROOT, env=None, split=False):
    """(exit code, output in the order it came, stdout alone if split)"""
    try: r = subprocess.run(cmd, cwd=cwd, env=env and {**os.environ, **env}, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE if split else subprocess.STDOUT, timeout=LIMIT)
    except subprocess.TimeoutExpired as e: return 124, (e.stdout or b"").decode(errors="replace") + f"\nended after {LIMIT} s\n", ""
    o = r.stdout.decode(errors="replace"); return (r.returncode, r.stderr.decode(errors="replace"), o) if split else (r.returncode, o, "")


def compiled(crate, args):
    """(exit code, messages, [(header, command, folder)]) of one crate."""
    rc, err, out = run(["cargo", "test", "-p", crate, *args, "--no-run", "--message-format=json-render-diagnostics"], split=True); units = []; doc = False
    for l in out.splitlines():
        if not l.startswith("{"): continue
        m = json.loads(l)
        if m.get("reason") != "compiler-artifact": continue
        t = m["target"]; d = os.path.dirname(m["manifest_path"])
        if os.path.basename(d) != crate: continue
        doc |= bool(t.get("doctest")) and "lib" in t["kind"]
        if not m.get("executable") or not m["profile"]["test"]: continue
        src = os.path.relpath(t["src_path"], d); units.append((f"     Running {'' if 'test' in t['kind'] else 'unittests '}{src} ({os.path.relpath(m['executable'], ROOT)})", [m["executable"]], d))
    units.sort(key=lambda u: ("unittests" not in u[0], u[0]))
    if doc: units.append((f"   Doc-tests {crate}", ["cargo", "test", "-p", crate, *args, "--doc"], ROOT))
    return rc, err, units


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("--jobs", type=int, default=12); ap.add_argument("--built"); ap.add_argument("--keep", action="store_true"); ap.add_argument("crates", nargs="+"); a = ap.parse_args()
    todo = [json.loads(c) for c in a.crates]; t0 = time.time(); red = []; pool = concurrent.futures.ThreadPoolExecutor(a.jobs)

    tree, cc, keys, held, before, made = K.Tree(ROOT), K.compiler(), {}, [], {}, threading.Event(); firsts = [(c["crate"], c["first"]) for c in todo if c.get("first")]
    for c in todo: keys[c["crate"]] = tree.key(c["crate"], cc, json.dumps(c, sort_keys=True))
    for c in list(todo) if a.keep else []:
        if old := K.load(keys[c["crate"]]): held.append((c["crate"], old)); todo.remove(c)

    def one(unit, after):
        head, cmd, d = unit; doc = cmd[0] == "cargo"; made.wait()
        rc, out, _ = run(cmd + (["--"] if doc and after else []) + after, d, None if doc else {"CARGO_MANIFEST_DIR": d, "CARGO_PKG_NAME": os.path.basename(d)})
        return rc, (out if doc and "Doc-tests" in out else head + "\n" + out)

    def report(c, t, broken, jobs, err):
        parts = [j.result() for j in jobs]; died = [p[0] for p in parts if p[0] not in (0, 101)]; bad = broken or any(p[0] for p in parts)
        text = f"== crate {c}\n{err}\n" + "\n".join(p[1] for p in parts) + ("\nerror: test failed\n" if any(p[0] for p in parts) else "") + (f"exit codes that no failed test explains: {died}\n" if died else "")
        with SAY: print(text + (f"\n== red {c}" if bad else "") + f"\n== done {c} {time.time() - t:.0f} s", flush=True)
        if bad: red.append(c)
        else: K.save(keys[c], text)

    def prepare():
        for name, cmd in firsts:
            if any(name == c["crate"] or name in tree.closure(c["crate"]) for c in todo): before[name] = run(["bash", "-c", cmd])
        made.set()

    def stream(crates, out):
        for c in crates:
            t = time.time(); name = c["crate"]; rc, err, units = compiled(name, c.get("args", [])); print(f"compiled {name} in {time.time() - t:.0f} s", file=sys.stderr, flush=True)
            if rc: out.append((name, t, True, [], err)); continue
            if c.get("first"): made.wait()
            f, o, _ = before.get(name, (0, "", ""))
            out.append((name, t, bool(f), [pool.submit(one, u, c.get("after", [])) for u in units], err + o + (f"\n== red {name}: its first step failed\n" if f else "")))

    lists = [[c for c in todo if ("--release" in c.get("args", [])) == r] for r in (False, True)]; ready = [[], []]
    ts = [threading.Thread(target=prepare)] + [threading.Thread(target=stream, args=x) for x in zip(lists, ready)]; [t.start() for t in ts]; [t.join() for t in ts]
    print(f"everything compiled after {time.time() - t0:.0f} s", file=sys.stderr, flush=True)
    if a.built:
        f, text = a.built.split("=", 1)
        with open(f + ".new", "w") as o: o.write(text + "\n")
        os.replace(f + ".new", f)
    ws = [threading.Thread(target=report, args=r) for r in ready[0] + ready[1]]; [w.start() for w in ws]; [w.join() for w in ws]
    missing = [c["crate"] for c in todo if c["crate"] not in {r[0] for r in ready[0] + ready[1]}]
    for c, (text, when) in held: print(f"{text}\n== kept {c}: nothing that its tests see has changed since this run at {time.strftime('%H:%M', time.gmtime(when))} UTC\n== done {c} 0 s", flush=True)
    print(f"tests: {len(todo)} crates in {time.time() - t0:.0f} s" + (f", {len(held)} kept from earlier runs of the same files" if held else "") + f", red: {' '.join(sorted(red)) or 'none'}" + (f", never started: {' '.join(missing)}" if missing else ""), flush=True); return 1 if red or missing else 0


if __name__ == "__main__":
    if sys.platform == "darwin": print("test_all.py compiles, so it runs on the build box only: tools/remote.sh python3 tools/test_all.py ..."); sys.exit(2)
    sys.exit(main())
