#!/usr/bin/env python3
"""Ship the source tree to a lane on the build box (called by tools/remote.sh).
  sync.py --lane L --dest user@host:/dir/ [--rsh "ssh ..."] -- <command line>
1. Snapshot the live tree into target/tools/stage/<lane>/, so what is checked is exactly what is sent.
2. Check every manifest. A broken crate stops only its own team (exit 4). If it would stop cargo for everybody, the others get that crate from the
   verified copy, or the tree without it when it was never verified.
3. PAL_BASE=green (opt-in): every crate except your own comes from the verified copy. PAL_LIVE=pal_core,pal_y adds crates you need live.
4. rsync by content, without copying file times: a file that changes always gets a new time on the box, even when an OLDER version replaces a
   newer one. With preserved times cargo would take the older file for unchanged and link the wrong code.
Your own crates are the ones after -p, else the lane name if it is a crate. --workspace means all."""
import argparse, contextlib, fcntl, os, re, shutil, subprocess, sys, time
import pallib as P, manifest_check as M

GREEN = os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev")
SKIP = ["/target", "/shots", "/.cargo", "/.git", "/dist"]


def say(s): print(f"sync: {s}", file=sys.stderr, flush=True)


def own_crates(cmd, lane, have):
    if "--workspace" in cmd or "--all" in cmd: return set(have)
    own = {b for a, b in zip(cmd, cmd[1:]) if a in ("-p", "--package")} | {m[1] for a in cmd if (m := re.fullmatch(r"(?:--package=|-p=?)(pal_\w+)", a))}
    own = {o.split("@")[0] for o in own} & set(have)
    return own or ({lane} & set(have))


def rsync(src, dst, *opts):
    r = subprocess.run(["rsync", "-rlpc", "--delete", *opts, src.rstrip("/") + "/", dst.rstrip("/") + "/"], stdin=subprocess.DEVNULL)
    if r.returncode: say(f"rsync failed ({r.returncode})"); sys.exit(r.returncode)


def stage(live, lane, cmd, green, env=os.environ):
    """Build the snapshot. Returns (dir, {crate: 'green'|'omitted'}, own). Exits 4 when an own manifest is broken."""
    d = os.path.join(P.STATE, "stage", lane); os.makedirs(d, exist_ok=True); snap = lambda: rsync(live, d, *[x for s in SKIP for x in ("--exclude", s)])
    snap(); have = sorted(x for x in os.listdir(os.path.join(d, "crates")) if os.path.isdir(os.path.join(d, "crates", x))); own = own_crates(cmd, lane, have)
    good = os.path.join(green, "good", "crates"); inside = os.path.realpath(live).startswith(os.path.realpath(green) + os.sep)
    if inside: own, good = set(have), ""                       # verifying a candidate copy: never patch it up with the old one
    def broken():
        try: return M.check_all(d)
        except ValueError as e: say(str(e)); sys.exit(4)
    bad = broken()
    if bad: time.sleep(float(env.get("PAL_SYNC_RETRY", 2))); snap(); bad = broken()     # someone may be between "manifest" and "file"
    if mine := {n: w for n, w in bad.items() if n in own}:
        for n, w in mine.items(): [say(f"STOPPED, crates/{n}/Cargo.toml ({M.owner(n)}): {x}") for _, x in w]
        say("nothing was sent. Fix the manifest or create the file, then run again."); sys.exit(4)
    bad = {n: w for n, w in bad.items() if any(e for e, _ in w)}
    swap = {}; live_set = own | {x for x in env.get("PAL_LIVE", "").split(",") if x}
    base = env.get("PAL_BASE", "live")
    if base not in ("live", "green"): say(f"PAL_BASE must be live or green, not {base}"); sys.exit(2)
    if base == "green" and not inside:
        if not os.path.isdir(good): say(f"PAL_BASE=green, but there is no verified copy in {green}"); sys.exit(2)
        swap = {n: "green" for n in have if n not in live_set and os.path.isdir(os.path.join(good, n))}
    for n in bad: swap[n] = "green" if good and os.path.isdir(os.path.join(good, n)) else "omitted"
    for n, how in swap.items():
        t = os.path.join(d, "crates", n)
        if how == "green": rsync(os.path.join(good, n), t)
        else: shutil.rmtree(t)
    for n in bad:
        for _, w in bad[n][:1]: say(f"note: {n} ({M.owner(n)}) has a broken manifest: {w}. You get " + ("its verified version." if swap[n] == "green" else "the tree without it."))
    if swap and (rest := {n: w for n, w in broken().items() if any(e for e, _ in w)}):
        users = [f"{n}: {w[0][1]}" for n, w in rest.items()]; say("STOPPED: this mix of live and verified crates does not fit together: " + "; ".join(users)); say("name the live crates you need in PAL_LIVE=a,b"); sys.exit(4)
    if base == "green" and not inside:
        when = (P.load_json(os.path.join(green, "good", ".green.json")) or {}).get("when"); say(f"base: verified copy{time.strftime(' of %H:%M', time.localtime(when)) if when else ''}; live: {' '.join(sorted(set(have) - set(swap)))}")
    return d, swap, own


@contextlib.contextmanager
def lane_lock(lane):
    os.makedirs(os.path.join(P.STATE, "stage"), exist_ok=True)
    with open(os.path.join(P.STATE, "stage", lane + ".lock"), "w") as f: fcntl.flock(f, fcntl.LOCK_EX); yield


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("--lane", required=True); ap.add_argument("--dest", required=True); ap.add_argument("--rsh"); ap.add_argument("cmd", nargs="*"); a = ap.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9_-]+", a.lane): sys.exit("bad lane name")
    with lane_lock(a.lane): d, _, _ = stage(P.ROOT, a.lane, a.cmd, GREEN); rsync(d, a.dest, "-z", *[x for s in SKIP for x in ("--exclude", s)], *(["-e", a.rsh] if a.rsh else []))


if __name__ == "__main__": main()
