#!/usr/bin/env python3
"""Ship the source tree to a lane on the build box (called by tools/remote.sh).
  sync.py --lane L --dest user@host:/dir/ [--rsh "ssh ..."] -- <command line>
1. Snapshot the live tree into target/tools/stage/<lane>/, so what is checked is exactly what is sent.
2. Check every manifest. A broken crate stops only its own team (exit 4). If it would stop cargo for everybody, the others get that crate from the
   verified copy, or the tree without it when it was never verified.
3. PAL_BASE=green (opt-in): every crate except your own comes from the verified copy. PAL_LIVE=pal_core,pal_y adds crates you need live.
4. rsync by content, without copying file times: a file that changes always gets a new time on the box, even when an OLDER version replaces a
   newer one. With preserved times cargo would take the older file for unchanged and link the wrong code.
5. Before that, the box takes what it already got from any other lane (/work/have, by content): after a landing the same files crossed this Mac's slow line once per copy
   (24 Dec, 40 jobs waiting). The box compares every file with our list by content. Only if it then finds the lane identical, with no file missing, too many or with other rights, step 4 is left out
   (it took 5 to 11 s of the upload seat to send nothing); in every other case step 4 compares every file again.
Your own crates are the ones after -p, else the lane name if it is a crate. --workspace means all."""
import argparse, contextlib, fcntl, hashlib, os, re, shlex, shutil, subprocess, sys, time, zlib
import pallib as P, manifest_check as M

GREEN = os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev")
SKIP = ["/target", "/shots", "/.cargo", "/.git", "/dist", "/base.tgz"]      # base.tgz: 4 MB in every private copy that nobody on the box reads; each fresh lane sent it (24 Dec)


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


# Runs on the box. ask: stdin lists "hash path" of the whole tree; files the lane lacks come from /work/have, the names of those that are nowhere are kept in a list. keep: after rsync, puts those there
BOX = r"""
import hashlib, os, sys, zlib
how, lane, have = sys.argv[1], sys.argv[2], "/work/have/"; os.makedirs(have, exist_ok=True); todo = os.path.join(lane, "target/run/.sent"); n = b = 0
def digest(p):
    try:
        with open(p, "rb") as f: return hashlib.sha256(f.read()).hexdigest()[:24]
    except OSError: return ""
def copy(a, z):
    t = z + ".new%d" % os.getpid(); os.makedirs(os.path.dirname(z), exist_ok=True)
    with open(a, "rb") as f, open(t, "wb") as g: g.write(f.read())
    os.replace(t, z)
if how == "keep":
    for p in open(todo).read().splitlines():
        h = digest(os.path.join(lane, p))
        if h and not os.path.exists(have + h): copy(os.path.join(lane, p), have + h)
else:
    miss = []; seen = set(); top = os.path.normpath(lane); skip = sys.argv[3].split(","); odd = 0
    for l in zlib.decompress(sys.stdin.buffer.read()).decode().splitlines():
        h, x, p = l.split(" ", 2); z = os.path.normpath(os.path.join(lane, p))
        if not z.startswith(top + "/") or os.path.islink(z): odd += 1; continue
        seen.add(z)
        same = digest(z) == h
        if os.path.exists(have + h):
            if not same: copy(have + h, z); n += 1; b += os.path.getsize(z); odd += digest(z) != h
        elif same: copy(z, have + h)
        else: miss.append(p); continue
        if os.stat(z).st_mode & 0o777 != int(x, 8): os.chmod(z, int(x, 8))
    for a, ds, fs in os.walk(top):
        if a == top: ds[:] = [d for d in ds if "/" + d not in skip]; fs = [f for f in fs if "/" + f not in skip]
        odd += sum(os.path.join(a, f) not in seen for f in fs) + sum(os.path.islink(os.path.join(a, d)) for d in ds)
    os.makedirs(os.path.dirname(todo), exist_ok=True); open(todo, "w").write("\n".join(miss)); print(n, b, len(miss), odd); print("\n".join(miss))
"""


def spare(d, dest, rsh):
    """Lets the box fill the lane from what it has. Returns (files that have to be sent, is the lane now identical); None and False if it did not work: then everything goes as before."""
    host, lane = dest.split(":", 1); rows = []; whole = True
    for a, ds, fs in os.walk(d):
        if a == d: ds[:] = [x for x in ds if "/" + x not in SKIP]; fs = [x for x in fs if "/" + x not in SKIP]
        whole = whole and not any(os.path.islink(os.path.join(a, x)) for x in ds) and bool(ds or fs)
        for f in fs:
            p = os.path.join(a, f)
            if os.path.islink(p) or os.path.getsize(p) > 50e6 or "\n" in f: whole = False; continue
            with open(p, "rb") as h: rows.append(hashlib.sha256(h.read()).hexdigest()[:24] + f" {os.stat(p).st_mode & 0o777:o} " + os.path.relpath(p, d))
    try: r = subprocess.run([*shlex.split(rsh), host, f"python3 -c {shlex.quote(BOX)} ask {shlex.quote(lane)} {','.join(SKIP)}"], input=zlib.compress("\n".join(rows).encode(), 9), capture_output=True, timeout=60); top, *names = r.stdout.decode().splitlines(); n, b, miss, odd = map(int, top.split())
    except (OSError, ValueError, subprocess.SubprocessError): return None, False
    if n: say(f"{n} files, {b / 1e6:.1f} MB, taken from what the box had; {miss} to send")
    if note := os.environ.get("PAL_SENT"):      # for seat.log: what has to cross the line at most, packed (rsync sends less of a file that changed a little)
        size = 0
        for x in names:
            with contextlib.suppress(OSError), open(os.path.join(d, x), "rb") as h: size += len(zlib.compress(h.read(), 6))
        with contextlib.suppress(OSError), open(note, "w") as h: h.write(f"{miss} {size}")
    return miss, whole and not miss and not odd


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("--lane", required=True); ap.add_argument("--dest", required=True); ap.add_argument("--rsh"); ap.add_argument("cmd", nargs="*"); a = ap.parse_args()
    if not re.fullmatch(r"[A-Za-z0-9_-]+", a.lane): sys.exit("bad lane name")
    with lane_lock(a.lane):
        d, _, _ = stage(P.ROOT, a.lane, a.cmd, GREEN); miss, same = spare(d, a.dest, a.rsh) if a.rsh and ":" in a.dest else (None, False)
        if not same: rsync(d, a.dest, "-z", *[x for s in SKIP for x in ("--exclude", s)], *(["-e", a.rsh] if a.rsh else []))
        if miss: h, l = a.dest.split(":", 1); subprocess.run([*shlex.split(a.rsh), h, f"python3 -c {shlex.quote(BOX)} keep {shlex.quote(l)}"], stdin=subprocess.DEVNULL, capture_output=True, timeout=60)      # for the next lane


if __name__ == "__main__": main()
