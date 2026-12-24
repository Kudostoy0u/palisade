#!/usr/bin/env python3
"""gate_tests.py [--rest] <tree>: tests of every crate of a candidate copy, on the build box, judged against qa/known_red.txt.   gate_tests.py --test: checks itself
--rest: the big run is in tests.raw already (written after <Palisade-dev>/next.source), only the clock tests and the verdict are left.
gate_tests.py --qa <source> <qa_word.txt> <log>...: QA's word for exactly this source. First line `pass <source>` or `fail <source> why`, then one line per slow test: `name | run | result`.
fuzz_brawl must be there with `run`. Ignored tests that QA does not name are listed as not run. 0 = pass, 1 = fail or not enough, 3 = no word for this source yet.
gate_tests.py --count <tree> <source> <qa_word.txt> <log>...: every test file of the tree is green, red or NOT TESTED, and so is every test marked ignored; 1 while anything is not tested. A file that
needs a feature, was cut off, never started or holds only ignored tests counts as not tested; a file without any test is left out. An ignored test counts as tested when a log shows it ran, or QA's file for
this source says so. Left out are only those whose row in qa/TESTPLAN.md, table "marked ignored", says that they draw, print or measure and so cannot fail.
Tests with a clock (qa/TESTPLAN.md, "Tests with a clock") are kept out of the big run and follow alone on reserved processors, three times each crate, the middle run counts: <Palisade-dev>/clock.raw. PAL_UNTESTED_OK="crate file;crate file" lets named ones through (Head of production decides); they stand in the stamp.
0 = nothing red except approved known failures; 1 = red; 2 = could not run. The last line printed is for the stamp. Raw log: <Palisade-dev>/tests.raw; status.sh shows tests.json.
qa/known_red.txt (QA writes, Head of production approves), one test per line:  crate | test | bug | owner | number | ends | state
  number: a piece of the test's output with the known value in braces, {520} of 3136 views fail; the largest value found must not be above it, and the text must be there. Or: none
  ends:   the promotion (PAL_PROMO) from which the exception no longer counts.   state: only `approved` counts.   Missing or broken file, or more than ten approved lines: no exceptions."""
import concurrent.futures, os, re, sys, time, tomllib
LIVE = os.path.abspath(os.path.dirname(os.path.abspath(__file__)) + "/../../.."); sys.path.insert(0, LIVE + "/tools")
import pallib as P, crate_tests as C
SKIP = ("pal_render",)                                  # exists on macOS only; the draw check of green.sh runs its shaders
SLOW = ("pal_qa",)                                      # a job of its own: it plays matches
EXTRA = {"pal_qa": "--release"}; LEAVE = {"pal_qa": "--skip fuzz_brawl"}   # fuzz_brawl: 10 to 40 minutes; QA runs it, with the ignored tests, on the same candidate
NOT = "Left to QA: fuzz_brawl and the ignored tests"


def manifest(tree, c):
    with open(f"{tree}/crates/{c}/Cargo.toml", "rb") as f: return tomllib.load(f)


def wanted(tree):
    """{(crate, file)} of every test program the tree has: the crate's own tests and each file in tests/."""
    r = set()
    for c in sorted(os.listdir(tree + "/crates")):
        d = f"{tree}/crates/{c}"
        if not os.path.exists(d + "/Cargo.toml"): continue
        r |= {(c, f) for f in ("src/lib.rs", "src/main.rs") if os.path.exists(f"{d}/{f}")}
        if os.path.isdir(d + "/tests"): r |= {(c, "tests/" + f) for f in os.listdir(d + "/tests") if f.endswith(".rs")}
    return r


def features(tree, c): return sorted({x for t in manifest(tree, c).get("test", []) for x in t.get("required-features", [])})


def table(tree, heading):
    """Rows of the first table below a heading of qa/TESTPLAN.md that starts like this."""
    try:
        with open(tree + "/qa/TESTPLAN.md") as f: part = f.read().split("\n## " + heading, 1)[1].split("\n## ", 1)[0]
    except (OSError, IndexError): return []
    rows = [[x.strip() for x in l.strip().strip("|").split("|")] for l in part.splitlines() if l.startswith("|")]; return [r for r in rows[2:] if len(r) >= 3]


def names(cell):
    """a, b, c_1 to 4 -> a b c_1 c_2 c_3 c_4"""
    r = []
    for x in cell.replace("`", "").split(","):
        m = re.fullmatch(r"(\w+_)(\d+) to (\d+)", x.strip()); r += [m[1] + str(i) for i in range(int(m[2]), int(m[3]) + 1)] if m else [x.strip()]
    return r


def clocks(tree): d = {}; [d.setdefault(c, []).extend(names(t)) for c, t, *_ in table(tree, "Tests with a clock")]; return d


def ignored(logs):
    """({(crate, test)} marked ignored in some program, {names that ran green somewhere})"""
    off, ran = set(), set()
    for log in logs:
        crate = None
        for l in log.splitlines():
            if m := re.match(r"== (?:crate|clock|ignored) (\w+)", l): crate = m[1]
            elif m := re.match(r"== mac (\w+)", l): crate = m[1]
            elif m := re.match(r"test (\S+)(?: - should panic)? \.\.\. (ignored|ok)", l): (off.add((crate, m[1].split("::")[-1])) if m[2] == "ignored" else ran.add(m[1].split("::")[-1]))
    return off, ran


def results(log):
    """{(crate, file): ok | FAILED | cut off | empty | [names of its tests, all ignored]}. A header belongs to the result right behind it (box logs are one stream)."""
    r = {}; crate = cur = None; off = []
    for l in log.splitlines():
        if m := re.match(r"== crate (\w+)", l): crate = m[1]; cur = None
        elif m := re.match(r"== mac (\w+) (\S+)", l): cur = (m[1], m[2]); r[cur] = "cut off"; off = []
        elif m := re.match(r"\s+Running (?:unittests )?(\S+\.rs) \(", l): cur = (crate, m[1]); r[cur] = "cut off"; off = []
        elif re.match(r"\s+Doc-tests ", l): cur = None
        elif m := re.match(r"test (\S+)(?: - should panic)? \.\.\. ignored", l): off.append(m[1].split("::")[-1])
        elif cur and (m := re.search(r"test result: (ok|FAILED)\. (\d+) passed(?:.* (\d+) filtered)?", l)): r[cur] = m[1] if m[1] != "ok" or int(m[2]) else off or ([] if int(m[3] or 0) else "empty"); cur = None
    return r


def word(source, text):
    """QA's file: (pass | fail | None if it is not about this source, first line, {test: (run | not run, result)})"""
    L = [l.strip() for l in text.splitlines() if l.strip()]; head = L[0].split() if L else []; ran = {}
    if len(head) < 2 or head[1] != source or head[0] not in ("pass", "fail"): return None, "", {}
    for l in L[1:]:
        p = [x.strip() for x in l.split("|")]
        if len(p) >= 2: ran[p[0]] = (p[1], " | ".join(p[2:]))
    return head[0], L[0], ran


def count(tree, source, text, logs, clock=""):
    got = results("\n".join(logs)); qa_ran = {t for t, v in word(source, text)[2].items() if v[0] == "run"}; ok = {x.strip() for x in os.environ.get("PAL_UNTESTED_OK", "").split(";") if x.strip()}; green = red = 0; miss = []
    off, ran = ignored(logs); timed = set(re.findall(r"^== clock (\w+): PASS$", clock, re.M)); done = ran | qa_ran | {t for c, ts in clocks(tree).items() if c in timed for t in ts}
    free = {(c, t) for c, ts, what, *_ in table(tree, "Tests that do not run by themselves") if re.match(r"(draw|print|measure)", what) for t in names(ts)}
    for w in sorted(wanted(tree)):
        g = got.get(w)
        if isinstance(g, list): g = "ok" if (any(t in done for t in g) and all(t in done or (w[0], t) in free for t in g) if g else w[0] in timed) else None      # []: everything in it was kept for the clock run
        if g == "ok": green += 1
        elif g == "FAILED": red += 1
        elif g != "empty": miss.append(" ".join(w))
    idle = sorted(f"{c} {t}" for c, t in off if t not in done and (c, t) not in free)
    print(f"test files: {green} green, {red} red, {len(miss)} NOT TESTED" + (": " + ", ".join(miss) if miss else "") + f"; ignored tests: {len(off)}, NOT TESTED {len(idle)}" + (": " + ", ".join(idle) if idle else "") + f", draw or print only {len(off & free)}")
    return 1 if (set(miss) | set(idle)) - ok else 0


def qa(source, text, logs):
    verdict, first, ran = word(source, text)
    if not verdict: print(f"QA has not given its word for source {source}"); return 3
    off = sorted({m.split("::")[-1] for t in logs for m in re.findall(r"^test (\S+)(?: - should panic)? \.\.\. ignored", t, re.M)} - set(ran)); short = ran.get("fuzz_brawl", ("", ""))[0] != "run"
    print(f"QA: {first}" + "".join(f"; {n}: {s}{', ' + r if r else ''}" for n, (s, r) in ran.items()) + ("; NOT TESTED: fuzz_brawl" if short else "") + (f"; ignored and not run: {', '.join(off)}" if off else ""))
    return 1 if verdict == "fail" or short else 0


def known(text, promo):
    """({(crate, test): (bug, number)}, why the file does not count or None)"""
    r = {}
    for n, l in enumerate(text.splitlines(), 1):
        l = l.strip()
        if not l or l[0] == "#": continue
        p = [x.strip() for x in l.split("|")]
        if len(p) != 7 or not all(p) or p[6] not in ("approved", "proposed") or not p[5].isdigit() or (p[4] != "none" and len(re.findall(r"\{[0-9.]+\}", p[4])) != 1): return {}, f"line {n} is malformed"
        if p[6] == "approved" and promo is not None and promo < int(p[5]): r[(p[0], p[1])] = (p[2], p[4])
    return (r, None) if len(r) <= 10 else ({}, f"{len(r)} approved lines, at most 10")


def output(log, crate, test):
    """What a failed test printed."""
    part = re.search(rf"^== crate {re.escape(crate)}$(.*?)(?=^== crate |\Z)", log, re.S | re.M)
    return "\n".join(re.findall(rf"^---- {re.escape(test)} stdout ----$(.*?)(?=^---- |^failures:|\Z)", part[1] if part else "", re.S | re.M))


def worse(number, out):
    if number == "none": return None
    a, was, b = re.fullmatch(r"(.*)\{([0-9.]+)\}(.*)", number).groups(); seen = [float(x) for x in re.findall(re.escape(a) + r"([0-9]+(?:\.[0-9]+)?)" + re.escape(b), out)]
    return "its number is not in the output" if not seen else f"now {max(seen):g}, known {was}" if max(seen) > float(was) else None


def judge(crates, log, ok):
    bad = [f"{c} does not build: {v['broken']}" for c, v in sorted(crates.items()) if v["broken"]]; used = []
    bad += [f"{c}: a test program died without naming a test" for c, v in sorted(crates.items()) if not v["broken"] and not v["failed"] and re.search(rf"^== red {re.escape(c)}$", log, re.M)]
    for c, v in sorted(crates.items()):
        for t in v["failed"]:
            w = worse(ok[(c, t)][1], output(log, c, t)) if (c, t) in ok else "not a known failure"
            if w: bad.append(f"{c} {t}: {w}")
            else: used.append(f"{c} {t} ({ok[(c, t)][0]})")
    red = {(c, t) for c, v in crates.items() for t in v["failed"]}
    return bad, used, [f"{c} {t}" for c, t in ok if (c, t) not in red]


def selftest():
    L = "== crate a\ntest t ... FAILED\nfailures:\n\n---- t stdout ----\nx: 520 of 9 fail\ny: 18 of 9 fail\n\nfailures:\n    t\ntest result: FAILED. 3 passed; 1 failed\n== crate b\ntest result: ok. 2 passed; 0 failed\n"
    r = C.parse(L); line = "a | t | QA-1 | X | {520} of 9 fail | 5 | approved"; j = lambda k, log=L: judge(C.parse(log), log, known(k, 4)[0])
    assert r["a"]["failed"] == ["t"] and r["b"]["passed"] == 2; assert j(line) == ([], ["a t (QA-1)"], []); assert j("")[0] == ["a t: not a known failure"]
    assert j(line.replace("520", "519"))[0]; assert j(line.replace("fail", "gone"))[0]; assert j(line.replace("| 5 |", "| 4 |"))[0]; assert j(line.replace("approved", "proposed"))[0]; assert not j(line.replace("{520} of 9 fail", "none"))[0]
    assert known(line, None)[0] == {}; assert known("a | t", 4)[1]; assert known("\n".join(line.replace("| t |", f"| t{i} |") for i in range(11)), 4)[1]; assert j("b | u | Q | X | none | 9 | approved")[2] == ["b u"]
    assert j(line, L.replace("== crate b\n", "== crate b\nerror[E0432]: no\nerror: could not compile `b`\n"))[0]
    import contextlib, io
    def w(t): o = io.StringIO(); return (contextlib.redirect_stdout(o).__enter__(), qa("abc", t, ["test m::slow ... ignored\n"]), contextlib.redirect_stdout(sys.__stdout__).__enter__(), o.getvalue())[1::2]
    assert w("")[0] == 3 and w("pass abd\nfuzz_brawl | run | ok")[0] == 3 and w("pass abc")[0] == 1 and w("fail abc x\nfuzz_brawl | run | ok")[0] == 1; assert w("pass abc\nfuzz_brawl | run | 2560 min")[0] == 0 and "not run: slow" in w("pass abc\nfuzz_brawl | run | 2560 min")[1]
    q = results("== crate a\n     Running unittests src/lib.rs (target/x)\ntest result: ok. 1 passed\n     Running tests/b.rs (target/y)\ntest result: FAILED. 1 passed\n     Running tests/c.rs (t)\n== crate b\n== mac r tests/d.rs\ntest result: ok. 1 passed\n== crate e\n     Running tests/e.rs (t)\ntest m::x ... ignored\ntest result: ok. 0 passed; 0 failed; 1 ignored\n     Running unittests src/main.rs (t)\ntest result: ok. 0 passed\n")
    assert q == {("a", "src/lib.rs"): "ok", ("a", "tests/b.rs"): "FAILED", ("a", "tests/c.rs"): "cut off", ("r", "tests/d.rs"): "ok", ("e", "tests/e.rs"): ["x"], ("e", "src/main.rs"): "empty"}
    assert names("a, `b`, c_1 to 3") == ["a", "b", "c_1", "c_2", "c_3"]; assert ignored(["== crate a\ntest m::x ... ignored\ntest y ... ignored, long\n== ignored a\ntest m::x ... ok\n"]) == ({("a", "x"), ("a", "y")}, {"x"}); assert clocks(LIVE) and all(len(t) > 3 and " " not in t for ts in clocks(LIVE).values() for t in ts)
    assert "died" in j("", "== crate a\nrunning 1 test\nerror: test failed\n\n== red a\n")[0][0]; print("ok")


def main():
    if sys.argv[1:] == ["--test"]: return selftest()
    if sys.argv[1:2] == ["--qa"]: return qa(sys.argv[2], open(sys.argv[3], errors="replace").read() if os.path.exists(sys.argv[3]) else "", [open(f, errors="replace").read() for f in sys.argv[4:]])
    if sys.argv[1:2] == ["--count"]: return count(sys.argv[2], sys.argv[3], open(sys.argv[4], errors="replace").read() if os.path.exists(sys.argv[4]) else "", [open(f, errors="replace").read() for f in sys.argv[5:]], open(C.GREEN + "/clock.raw", errors="replace").read() if os.path.exists(C.GREEN + "/clock.raw") else "")
    rest = sys.argv[1:2] == ["--rest"]; sys.argv[1:2] = [] if rest else sys.argv[1:2]
    tree = os.path.abspath(sys.argv[1]); have = [n for n in sorted(os.listdir(tree + "/crates")) if os.path.exists(f"{tree}/crates/{n}/Cargo.toml") and n not in SKIP]
    promo = os.environ.get("PAL_PROMO", ""); promo = int(promo) if promo.isdigit() else None
    clock = clocks(tree); lane = {"PAL_LANE": os.environ.get("PAL_GATE_LANE", "green_tests")}
    if not clock: print("qa/TESTPLAN.md has no table 'Tests with a clock': they run among the others")
    def args(c): return " ".join(filter(None, [EXTRA.get(c), "--features " + ",".join(f) if (f := features(tree, c)) else ""]))
    def after(c): x = " ".join(filter(None, [LEAVE.get(c), *("--skip " + t for t in clock.get(c, []))])); return " -- " + x if x else ""
    # pal_world judges the island with the real meshes: without this cache (made in the same lane) its tests see boxes and fail once a new region is switched on.
    CACHE = "cargo run --release -p pal_world --features props --example cache_props 2>&1"
    # Two jobs in one checkout: remote.sh ends a job after an hour, and pal_qa plays matches for minutes. A crate that did not get its turn is missing below and stops the promotion.
    def job(names):
        sh = "rc=0; for c in " + " ".join(names) + "; do t=$SECONDS; echo \"== crate $c\"; [ $c != pal_world ] || " + CACHE + " || { rc=1; echo \"== red $c: no cache of the real meshes\"; }; x=\"--no-fail-fast\"; case $c in " + " ".join(f"{c}) x=\"--no-fail-fast {args(c)}{after(c)}\" ;;" for c in names) + " esac; cargo test -p $c $x 2>&1 || { rc=1; echo; echo \"== red $c\"; }; echo; echo \"== done $c $((SECONDS-t)) s\"; done; exit $rc"
        return P.run([tree + "/tools/remote.sh", "bash", "-c", sh], timeout=5400, cwd=tree, env=lane)
    t0 = time.time()
    raw = C.GREEN + "/tests.raw"
    if rest:
        if not os.path.exists(raw) or os.path.getmtime(raw) < os.path.getmtime(C.GREEN + "/next.source"): print("tests.raw is not from this source: run the whole gate"); return 2
        with open(raw, errors="replace") as f: runs = [(0, f.read(), "", False)]
    else:
        with concurrent.futures.ThreadPoolExecutor(2) as pool: runs = list(pool.map(job, [g for g in ([c for c in have if c not in SLOW], [c for c in have if c in SLOW]) if g]))
    log = "\n".join(x[1] for x in runs); late = any(x[3] for x in runs); secs = time.time() - t0; cut = [c for c in have if f"\n== done {c}" not in log]
    if not rest:
        with open(raw, "w") as f: f.write(log)
    sh = "; ".join(f"echo '== clock {c}'; if bash /work/bin/timing.sh 3 cargo test -p {c} {args(c)} -- --include-ignored --nocapture {' '.join(ts)} 2>&1; then echo '== clock {c}: PASS'; else echo '== clock {c}: FAIL'; fi" for c, ts in sorted(clock.items()) if c in have)
    craw = P.run([tree + "/tools/remote.sh", "bash", "-c", sh], timeout=3600, cwd=tree, env=lane)[1] if sh else ""
    with open(C.GREEN + "/clock.raw", "w") as f: f.write(craw)
    slow = [f"clock tests of {c} ({', '.join(ts)}): {'too slow in most of three runs' if f'== clock {c}: FAIL' in craw else 'did not finish'}" for c, ts in sorted(clock.items()) if c in have and f"== clock {c}: PASS" not in craw]
    for l in craw.splitlines():
        if l.startswith(("timing: run", "== clock")): print(l[:200])
    r = C.parse(log)
    if late or cut or set(have) - set(r): print(f"NOT RUN to the end: {', '.join(cut) or '?'}" + (" (out of time)" if late else "")); [print("  " + l[:200]) for x in runs for l in x[1].splitlines()[-3:]]; return 2
    P.save_json(C.OUT, dict(when=time.time(), stamp="candidate " + time.strftime("%H:%M"), minutes=round(secs / 60, 1), crates=r))
    try: ok, why = known(open(tree + "/qa/known_red.txt").read(), promo)
    except OSError: ok, why = {}, "file is missing"
    if why: print(f"qa/known_red.txt does not count: {why}")
    elif promo is None: print("PAL_PROMO is not set: no known failure counts")
    bad, used, old = judge(r, log, ok); bad += slow; [print("RED: " + b) for b in bad]; [print(f"known failure is green now, take the line out: {o}") for o in old]
    print(f"{sum(c['passed'] for c in r.values())} tests passed in {len(r)} crates ({secs / 60:.0f} min), {len(bad)} red; clock tests alone, three runs: {len([c for c in clock if c in have]) - len(slow)} of {len([c for c in clock if c in have])} crates in time; known failures: {', '.join(used) or 'none'}. {NOT}"); return 1 if bad else 0


if __name__ == "__main__": sys.exit(main())
