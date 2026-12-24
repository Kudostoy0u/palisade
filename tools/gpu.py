"""See tools/gpu.sh. Commands run from the workspace root."""
import mmap, os, re, signal, subprocess, sys, time
import farmac as F, homes, laptop, pallib as P


class Owner:
    """While the owner plays, the GPU is his (Director, 23 Dec 22:40): nothing starts, and what runs stands still until he has stopped. The slot stays taken meanwhile, so nobody overtakes."""
    def __init__(self): self.held, self.due = [], 0.0
    def wait(self):
        said = False
        while laptop.playing() is not None:
            if not said: print("       the owner is playing: this job starts when he has stopped", file=sys.stderr, flush=True); said = True
            time.sleep(5)
    def look(self, pid):
        """Every 3 s beside a running job: stand still, or go on."""
        if time.monotonic() < self.due: return
        self.due = time.monotonic() + 3; plays = laptop.playing() is not None
        if plays:
            if not self.held: print("       the owner is playing: this job stands still until he has stopped", file=sys.stderr, flush=True)
            for p in laptop.below(laptop.table(), [pid]) - set(self.held): self.send(p, signal.SIGSTOP); self.held.append(p)
        elif self.held: self.go()
    def go(self):
        for p in self.held: self.send(p, signal.SIGCONT)
        self.held = []
    @staticmethod
    def send(p, n):
        try: os.kill(p, n)
        except OSError: pass


def cold(cmd):
    """One line when the game is about to compute its content on this laptop because its cache is missing, else None. The game itself says which files it needs (--content-list)."""
    game = next((x for x in cmd if os.path.basename(x).startswith("pal_app") and os.path.isfile(x) and os.access(x, os.X_OK)), None)
    if not game or {"--no-cache", "--bake", "--clear-cache"} & set(cmd): return None
    env = {**os.environ, **dict(x.split("=", 1) for x in cmd[:cmd.index(game)] if re.match(r"[A-Z_]+=", x))}; home = env.get("PALISADE_HOME"); seed = cmd[cmd.index("--world-seed"):][:2] if "--world-seed" in cmd else []
    try:
        with open(game, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as m:
            if m.find(b"--content-list") < 0: return None      # an older build would start a match instead
        whole = subprocess.run([game, "--content-list", *seed], capture_output=True, text=True, timeout=10, env=env).stdout.split(); need = [x for x in whole if x.startswith(("mesh_", "world_", "textures_"))]
    except (OSError, ValueError, subprocess.SubprocessError): return None
    lib = os.path.expanduser("~/Library/Caches/Palisade"); lacks = lambda d: [x for x in need if not os.path.exists(os.path.join(d, x))]; here = os.path.join(home, "cache") if home else lib
    homes.note(here)
    if any(not os.path.exists(os.path.join(here, x)) for x in whole) and (n := homes.lend(here, whole)): print(f"       {n} baked files taken from the store (clones, no space)", file=sys.stderr, flush=True)
    if old := homes.prune(here, whole): print(f"       {old / 1e6:.0f} MB of old baked versions removed from {here}: the newest of each kind and what was used in the last 45 minutes stay", file=sys.stderr, flush=True)
    if not (gone := lacks(here)): return None
    good = os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev"); other = next((h for h in (P.rp("shots", "pal_app", "home"), good + "/good/shots/pal_app/home", good + "/next/shots/pal_app/home") if not lacks(h + "/cache")), None)
    return f"       cold start: {len(gone)} of {len(need)} cache files are missing in {here}, so the game computes them on this laptop. " + (f"They are all in {other}/cache, but not ready to be cloned yet: try again in two minutes. Never start with that home itself: the game would delete what its own version does not need" if other else "Bake first: crates/pal_app/scripts/bake.sh")


# $PAL_DRAW PROGRAM ... inside a script: that one program becomes a job of its own, from the folder the script stands in (DRAW below).
base = os.environ.pop("PAL_DRAW_CWD", None)
if base:
    def full(a, named=False):
        p = os.path.join(base, a); return p if a and a[0] not in "/-~" and (named or "/" in a and os.path.isdir(os.path.dirname(p))) else a
    sys.argv[1:] = [full(a, b in ("--out", "-o", "--script", "--sound")) for b, a in zip([""] + sys.argv[1:], sys.argv[1:])]
    os.environ.update({k: full(v) for k, v in os.environ.items() if k.startswith("PAL") and k != "PAL_DRAW"})
DRAW = os.path.expanduser("~/.palisade/draw")      # a path without spaces, so that ${PAL_DRAW:-} works unquoted
CALL = """#!/bin/bash
# Written by tools/gpu.py: one program of a script, on whichever machine is free
export PAL_DRAW_CWD="$PWD"; exec "$PAL_DRAW_TOOLS/gpu.sh" "$@"
"""


def script_text(cmd):
    """What a script or a bash -c would run, without comments; None if the job is a program."""
    for i, a in enumerate(cmd[:4]):
        if a == "-c" and i + 1 < len(cmd): return cmd[i + 1]
        if a.endswith((".sh", ".zsh")) and os.path.isfile(a):
            with open(a, errors="replace") as f: return "\n".join(l for l in f.read().splitlines() if not l.lstrip().startswith("#"))
    return None


HINT = "a script stays on this Mac for its whole length. Write ${PAL_DRAW:-} in front of each program in it that draws: then every picture goes to whichever machine is free (docs/ENGINEERING.md, The rented Mac)"
mac = P.rp("tools", "mac.sh")
if os.path.basename(sys.argv[1]) == "mac.sh" and os.path.exists(mac):        # it builds first and takes the slot itself when the program starts
    with open(mac) as f:
        if "tools/gpu.sh" in f.read(): os.execv(sys.argv[1] if os.path.exists(sys.argv[1]) else mac, sys.argv[1:])
if "pal_app" in " ".join(sys.argv[1:4]) and {"--help", "--version", "list"} & set(sys.argv[2:]): os.execvp(sys.argv[1], sys.argv[1:])      # draws nothing
hit = P.opens_window(sys.argv[1:])
if hit and P.window_refused(hit): sys.exit(2)
# A script that calls `mac.sh run` would hold the slot during every build in it. mac.sh takes the slot itself, run by run, so such a script needs none.
script = next((a for a in sys.argv[1:4] if a.endswith(".sh") and os.path.isfile(a)), None)
if script:
    with open(script, errors="replace") as f: text = "\n".join(l for l in f.read().splitlines() if not l.lstrip().startswith("#"))
    if "mac.sh run" in text and "target/mac/" not in text and "gpu.sh" not in text:
        print(f"       {os.path.basename(script)} runs without the GPU slot: mac.sh run in it takes the slot for each program", file=sys.stderr, flush=True); os.execvp(sys.argv[1], sys.argv[1:])
text = script_text(sys.argv[1:])
if text and "PAL_DRAW" in text and P.gpu_kind(sys.argv[1:]) in ("look", "film"):      # it takes no slot itself: every program in it does
    if not os.path.exists(DRAW) or open(DRAW).read() != CALL:
        with open(f"{DRAW}.{os.getpid()}", "w") as f: f.write(CALL)
        os.chmod(f.name, 0o755); os.replace(f.name, DRAW)
    os.environ.update(PAL_DRAW=DRAW, PAL_DRAW_TOOLS=P.rp("tools"), PAL_GPU=P.gpu_kind(sys.argv[1:])); os.environ.setdefault("PAL_TEAM", P.gpu_team(sys.argv[1:]) or "")
    if not os.environ["PAL_TEAM"]: del os.environ["PAL_TEAM"]
    os.nice(max(0, 15 - os.nice(0))); os.execvp(sys.argv[1], sys.argv[1:])
if text and F.ready() and P.gpu_kind(sys.argv[1:]) in ("look", "film"): print("       " + HINT, file=sys.stderr, flush=True)


def slow():
    """After every 5 minutes in the line here: is the rented Mac standing free meanwhile?"""
    if job is None and F.ready() and not F.at_work(): print("       the rented Mac is free, but this job cannot go there: " + (HINT if text else "it is a measurement, a promotion, or names files that cannot travel"), file=sys.stderr, flush=True)


def clip_here(since):
    """PAL_CLIP on this Mac: every series of the film becomes a clip with encode.sh, inside this turn; twelve stills of each stay. Exit code."""
    out = next((sys.argv[i + 1] for i, x in enumerate(sys.argv[:-1]) if x == "--out"), None); s = {}; bad = 0
    if not out or not os.path.isdir(out): return 0
    for e in os.scandir(out):
        if (m := F.SERIES.fullmatch(e.name)) and e.stat().st_mtime >= since - 1: s.setdefault((m[1], len(m[2])), []).append(e.path)
    s = {k: sorted(l) for k, l in s.items() if len(l) >= 30}
    for (n, w), l in s.items():
        keep = {l[i * (len(l) - 1) // 11] for i in range(12)}; stills = [(p, p + ".still") for p in keep]; [os.link(a, b) for a, b in stills]
        bad |= subprocess.run([P.rp("tools", "encode.sh"), "--mac", f"{out}/{n}_%0{w}d.png", F.named(os.environ["PAL_CLIP"], ("@" if len(s) > 1 else "") + n + ".pal_clip.mp4")]).returncode; [os.replace(b, a) for a, b in stills]
    return bad


def here():
    """Runs the command on this Mac, inside the slot, and returns its exit code."""
    if hit and P.window_refused(hit, use=True): sys.exit(2)      # the permission may have ended while this waited
    # A game start took 318 % of the processor (23 Dec): nice 15 and three threads for whatever runs here, unless the caller set the number. Real measuring runs (PAL_GPU=measure, the Director's word) start as they are
    gentle = P.gpu_kind(sys.argv[1:]) != "measure"; nice = os.path.basename(sys.argv[1]) == "nice"      # do not add to a nice of the caller's
    if gentle: os.environ.setdefault("RAYON_NUM_THREADS", "3")
    owner.wait()
    if line := cold(sys.argv[1:]): print(line, file=sys.stderr, flush=True)
    if any(a.endswith((".sh", ".zsh")) or a == "-c" for a in sys.argv[1:4]):
        try:
            lent, old = homes.ready(sys.argv[1:], os.getcwd())
            if lent or old: print(f"       {lent} baked files taken from other homes (clones, no space), {old / 1e6:.0f} MB of replaced ones removed", file=sys.stderr, flush=True)
        except Exception as e: print(f"       sharing baked files: {e!r}", file=sys.stderr, flush=True)      # the job matters more
    began_here = time.time()
    p = subprocess.Popen(sys.argv[1:], cwd=base, preexec_fn=(lambda: os.nice(max(0, 15 - os.nice(0)))) if gentle and not nice else None)
    for s in (signal.SIGINT, signal.SIGTERM): signal.signal(s, lambda n, _: (p.send_signal(n), owner.go()))      # the slot is released only when the command has ended
    while True:
        try:
            c = p.wait(1.0); return clip_here(began_here) or c if c == 0 and os.environ.get("PAL_CLIP") and "--film" in sys.argv else c
        except subprocess.TimeoutExpired: owner.look(p.pid)
        if not hit and (kids := P.window_children(p.pid)) and P.window_refused(kids[0][1], use=True):      # a script started it in a way the check above could not see
            P.end_chain(p.pid, p.poll); return 2      # the slot goes to the next one only when nothing of this job lives


began = time.time(); owner, job, far = Owner(), None, F.Slot(sys.argv[1:])
try: job = None if hit else F.plan(sys.argv[1:])      # None without a rented Mac, and for everything that must stay here
except Exception as e: print(f"       rented Mac: {e!r}; this job runs here", file=sys.stderr, flush=True)
# A film writes 3 to 6 GB of frames before the clip is made (24 Dec: two of them, 18 GB free): while this disk is short it goes only to the rented Mac, where the clip is made too (Production, 24 Dec 01:47)
FILM = 23
away = bool(os.environ.get("PAL_CLIP")) and "--film" in sys.argv and P.free_gb() < FILM
if away and not job: P.fail(f"a film needs {FILM} GB free on this Mac (now {P.free_gb():.0f}), and this one cannot go to the rented Mac: " + ("it is off" if not F.ready() else "start the program directly with tools/gpu.sh, without PAL_HERE and without a script around it")); sys.exit(2)
if away: print("       film: only on the rented Mac, this disk is short", file=sys.stderr, flush=True)
try:
    code = None
    while code is None:
        while base and (w := next((x for x in P.gpu_queue()[1] if x.get("team") and x.get("team") == P.gpu_team(sys.argv[1:])), None)) and time.time() - began < 1800: time.sleep(3)      # half a script must not end because another job of the team waits
        with P.gpu_slot(wait=float(os.environ.get("PAL_GPU_WAIT", 1800)), what=sys.argv[1:], far=far.take if job else None, slow=slow, only_far=away) as where:
            if where == "here": code = here(); break
            try: code = F.run(job, owner.wait, far.free)
            finally: far.free()
        if code is None and away: P.fail("the rented Mac could not make this film (the line above says why); nothing was drawn here because the disk is short"); sys.exit(1)
        job = None      # it could not run there: it queues here
except TimeoutError as e: P.fail(str(e)); sys.exit(5)
except P.AlreadyWaiting as e: P.fail(str(e)); sys.exit(6)
except OSError as e: P.fail(f"{sys.argv[1]}: {e.strerror}"); sys.exit(127)
try: homes.settle(began)
except Exception as e: print(f"       sharing baked files: {e!r}", file=sys.stderr, flush=True)
sys.exit(code if code >= 0 else 128 - code)
