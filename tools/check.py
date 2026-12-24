#!/usr/bin/env python3
"""The gate. For each crate (dependencies first): static checks, cargo build, cargo test, cargo clippy.
  tools/check.sh                 every crate whose content (or whose local dependencies) changed since it last passed
  tools/check.sh --crate pal_x   just that crate (repeatable). Use this while others are working: cargo has one lock.
  tools/check.sh --quick         manifests and static checks only, no compiler, 5 to 15 s
Options: --force (ignore stamps), --no-clippy, --no-test, --strict (warnings and stubs fail), --test-args '...'
pal_qa is slow and wants --release (qa/TESTPLAN.md), so it only runs when named.
Exit: 0 pass, 1 fail, 3 disk below the 4 GB floor."""
import argparse, json, os, re, shlex, sys, time
import pallib as P, static_checks as S, manifest_check as M

STAMPS = os.path.join(P.STATE, "check")
# The code base is deliberately dense, so style and complexity lints are off; what stays finds bugs or lost time.
CLIPPY = ["-A", "clippy::all", "-D", "clippy::correctness", "-W", "clippy::suspicious", "-W", "clippy::perf",
          "-D", "clippy::todo", "-D", "clippy::unimplemented", "-D", "clippy::dbg_macro", "-W", "clippy::mem_forget",
          "-W", "clippy::large_stack_arrays", "-W", "clippy::rc_buffer",
          "-A", "clippy::suspicious_arithmetic_impl", "-A", "clippy::suspicious_else_formatting", "-A", "clippy::possible_missing_else", "-A", "clippy::approx_constant", "-A", "clippy::type_complexity", "-A", "clippy::large_enum_variant",
          "-A", "clippy::needless_range_loop", "-A", "clippy::too_many_arguments"]


MAC = {"pal_render": ("--lib", "ui_shader", "draws")}        # empty without macOS, so the Linux box would prove nothing: its tests are compiled there for macOS and run here
PART = {"pal_app": "window and renderer", "pal_ui": "CoreText", "pal_audio": "the audio device"}      # the box checks the rest of these crates


def cargo(args, crate, timeout):
    """Run cargo (always on the build box when called from a Mac), return (ok, errors, warnings, seconds, raw_tail) with diagnostics limited to `crate`."""
    code, out, secs, to = P.run([*([P.rp("tools", "remote.sh")] if sys.platform == "darwin" else []), "cargo", *args[:1], "-p", crate, "--message-format", "json", *args[1:]], timeout=timeout)
    errs, warns, tail = [], [], []
    for l in out.splitlines():
        if not l.startswith("{"): tail.append(l); continue
        try: m = json.loads(l)
        except ValueError: tail.append(l); continue
        if m.get("reason") != "compiler-message": continue
        d = m["message"]; sp = next((s for s in d["spans"] if s["is_primary"]), None)
        where = f'{sp["file_name"]}:{sp["line_start"]}: ' if sp else ""
        txt = f'{where}{d["message"].splitlines()[0]}'
        mine = f"/{crate}#" in m["package_id"] or f"/{crate}@" in m["package_id"] or m["target"]["name"] == crate
        if d["level"] == "error" and sp: errs.append(txt if mine else f"[dependency] {txt}")
        elif d["level"] == "warning" and mine and sp: warns.append(txt)
    if to:      # cargo sums up failures only at the end of a test file, which a stopped run never reaches
        text = "\n".join(tail); f = re.findall(r"Running (?:unittests )?(\S+)", text); long = re.findall(r"test (\S+) has been running for over", text); done = set(re.findall(r"test (\S+) \.\.\. (?:ok|FAILED|ignored)", text))
        errs += [f"timed out after {timeout} s" + (f", in {f[-1]}" if f else "")] + [f"still running: {t}" for t in dict.fromkeys(long) if t not in done] + [f"failed before: {t}" for t in dict.fromkeys(re.findall(r"test (\S+) \.\.\. FAILED", text))]
    return code == 0, list(dict.fromkeys(errs)), list(dict.fromkeys(warns)), secs, tail


def check_crate(n, cr, a):
    st = dict(hash=P.fingerprint(n, cr), when=time.time(), build=None, test=None, clippy=None, warnings=0, passed=0, failed=0)
    if sys.platform == "darwin" and n in MAC:
        good, notrun = True, False
        for t in MAC[n]:      # all of them, also after a failure: the gate should name everything that is red
            what = "unit tests" if t == "--lib" else t; code, out, secs, to = P.mac_cargo("test", "-p", n, *([t] if t == "--lib" else ["--test", t]), gate=True, env={"PAL_NO_DRAW": "1"} if t == "ui_shader" else None); r = re.search(r"test result: ok\. (\d+) passed; 0 failed", out)
            if code == 0 and not to and r and int(r[1]): st["passed"] += int(r[1]); P.ok(f"{n} {what}: {r[1]} passed ({secs:.0f} s)")
            elif code == 5: notrun = True; P.warn(f"{n} {what} NOT RUN: no turn on the GPU within 30 minutes. That says nothing about the crate; run the check again")
            else: good = False; st["failed"] += 1; P.fail(f"{n} {what}" + (" timed out" if to else ": no test ran" if code == 0 else "")); [P.info(l) for l in [l for l in out.splitlines() if re.search(r"error|panicked|% red|FAILED|not running|STOPPED", l)][:10] or out.splitlines()[-6:]]
        st["build"] = st["test"] = good
        if good and notrun: st["test"] = None; return None
        if good: P.ok(f"{n} builds for macOS, every shader compiles"); P.warn(f"{n}: clippy was not run (it is empty on Linux)")
        st.update(ok=good and st["hash"] == P.fingerprint(n, cr), complete=False); P.save_json(os.path.join(STAMPS, n + ".json"), st); return good
    if sys.platform == "darwin" and n in PART: P.info(f"{n}: checked on Linux, so without {PART[n]}")
    good = True
    def step(name, args, to):
        nonlocal good
        okk, errs, warns, secs, tail = cargo(args, n, to); st[name] = okk
        text = "\n".join(tail)
        if name == "test":
            r = re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed", text)
            st["passed"], st["failed"] = sum(int(x) for x, _ in r), sum(int(y) for _, y in r)
        if name != "test" and warns:
            st["warnings"] = max(st["warnings"], len(warns)); P.warn(f"{n} {name}: {len(warns)} warnings: {warns[0]}")
            for w in warns[1:4]: P.info(w)
            if a.strict: good = False
        if okk: P.ok(f"{n} {name} {secs:.1f} s" + (f", {st['passed']} tests" if name == "test" else ""))
        else:
            good = False; P.fail(f"{n} {name} ({secs:.1f} s)")
            show = errs[:8] or [l for l in tail if re.search(r"panicked|FAILED|failed|error", l)][:10] or tail[-6:]
            for e in show: P.info(e)
        return okk
    built = step("build", ["build"], 1800)
    if built and not a.no_test: step("test", ["test", "--no-fail-fast", *(["--release"] if n == "pal_qa" else []), *(["--", *shlex.split(a.test_args)] if a.test_args else [])], 1800)
    if built and not a.no_clippy: step("clippy", ["clippy", "--no-deps", "--", *CLIPPY], 1800)
    # Files may have been edited during the run (other agents): only keep a stamp for the content that was really checked.
    st["ok"] = good and st["hash"] == P.fingerprint(n, cr)
    st["complete"] = not (a.no_test or a.no_clippy)
    P.save_json(os.path.join(STAMPS, n + ".json"), st)
    return good


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--crate", action="append"); ap.add_argument("--test-args", default="")
    for f in ("--quick", "--force", "--no-clippy", "--no-test", "--strict"): ap.add_argument(f, action="store_true")
    a = ap.parse_args(); P.hold_wait("local"); t0 = time.time(); cr = P.crates()
    names = a.crate or [n for n in P.topo(cr) if n != "pal_qa"]
    if bad := [n for n in names if n not in cr]: sys.exit(f"unknown crate {', '.join(bad)}; have {' '.join(cr)}")
    P.ok(f"disk {P.disk_guard():.1f} GB free")
    failed, notrun = [], []
    for n in names:
        if cr[n].get("broken"): failed.append(n)
    P.head("manifests")
    if M.report(a.crate): failed.append("manifests")
    stat = S.report(names, cr, ownership=not a.crate)
    # Stubs are expected while a crate is under construction; they fail the gate for a named crate, or with --strict.
    if stat and (a.crate or a.strict or a.quick): failed.append("static checks")
    if not a.quick:
        P.head("cargo on the build box" if sys.platform == "darwin" else "cargo")
        skipped, todo = [], []
        for n in names:
            old = P.load_json(os.path.join(STAMPS, n + ".json"), {})
            fresh = old.get("ok") and old.get("complete") and old.get("hash") == P.fingerprint(n, cr)
            (skipped if fresh and not a.force else todo).append(n)
        if skipped: P.ok(f"unchanged since last pass: {' '.join(skipped)}")
        for n in todo:
            P.disk_guard()
            r = check_crate(n, cr, a)
            if r is None: notrun.append(n)
            elif not r: failed.append(n)
    P.head(f"{'FAILED: ' + ', '.join(dict.fromkeys(failed)) if failed else 'NOT RUN: ' + ', '.join(notrun) if notrun else 'PASS'}  ({time.time() - t0:.0f} s)")
    if stat and not failed: P.info("stubs/drift above are reported only; name the crate or use --strict to make them fail")
    if a.crate and not a.quick and not a.no_test and not a.no_clippy:      # how long teams wait for a gate
        try:
            with open(P.WAITS, "a") as f: f.write(json.dumps(dict(when=int(time.time()), kind="gate", who=" ".join(names)[:60], run=int(time.time() - t0), code=1 if failed else 2 if notrun else 0)) + "\n")
        except OSError: pass
    sys.exit(1 if failed else 2 if notrun else 0)


if __name__ == "__main__": main()
