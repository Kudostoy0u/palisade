"""See tools/gpu.sh. Commands run from the workspace root."""
import mmap, os, re, signal, subprocess, sys, time
import farmac as F, laptop, pallib as P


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
        need = [x for x in subprocess.run([game, "--content-list", *seed], capture_output=True, text=True, timeout=10, env=env).stdout.split() if x.startswith(("mesh_", "world_", "textures_"))]
    except (OSError, ValueError, subprocess.SubprocessError): return None
    lib = os.path.expanduser("~/Library/Caches/Palisade"); lacks = lambda d: [x for x in need if not os.path.exists(os.path.join(d, x))]; here = os.path.join(home, "cache") if home else lib
    if not (gone := lacks(here)): return None
    good = os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev"); other = next((h for h in (P.rp("shots", "pal_app", "home"), good + "/good/shots/pal_app/home", good + "/next/shots/pal_app/home") if not lacks(h + "/cache")), None)
    return f"       cold start: {len(gone)} of {len(need)} cache files are missing in {here}, so the game computes them on this laptop. " + (f"They are all in another folder: start it with PALISADE_HOME={other}" if other else "Bake first: crates/pal_app/scripts/bake.sh")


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
def here():
    """Runs the command on this Mac, inside the slot, and returns its exit code."""
    if hit and P.window_refused(hit, use=True): sys.exit(2)      # the permission may have ended while this waited
    # A game start took 318 % of the processor (23 Dec): nice 15 and three threads for whatever runs here, unless the caller set the number. Real measuring runs (PAL_GPU=measure, the Director's word) start as they are
    gentle = P.gpu_kind(sys.argv[1:]) != "measure"; nice = os.path.basename(sys.argv[1]) == "nice"      # do not add to a nice of the caller's
    if gentle: os.environ.setdefault("RAYON_NUM_THREADS", "3")
    owner.wait()
    if line := cold(sys.argv[1:]): print(line, file=sys.stderr, flush=True)
    p = subprocess.Popen(sys.argv[1:], preexec_fn=(lambda: os.nice(max(0, 15 - os.nice(0)))) if gentle and not nice else None)
    for s in (signal.SIGINT, signal.SIGTERM): signal.signal(s, lambda n, _: (p.send_signal(n), owner.go()))      # the slot is released only when the command has ended
    while True:
        try: return p.wait(1.0)
        except subprocess.TimeoutExpired: owner.look(p.pid)
        if not hit and (kids := P.window_children(p.pid)) and P.window_refused(kids[0][1], use=True):      # a script started it in a way the check above could not see
            P.end_chain(p.pid, p.poll); return 2      # the slot goes to the next one only when nothing of this job lives


owner, job, far = Owner(), None, F.Slot(sys.argv[1:])
try: job = None if hit else F.plan(sys.argv[1:])      # None without a rented Mac, and for everything that must stay here
except Exception as e: print(f"       rented Mac: {e!r}; this job runs here", file=sys.stderr, flush=True)
try:
    code = None
    while code is None:
        with P.gpu_slot(wait=float(os.environ.get("PAL_GPU_WAIT", 1800)), what=sys.argv[1:], far=far.take if job else None) as where:
            if where == "here": code = here(); break
            try: code = F.run(job, owner.wait)
            finally: far.free()
        job = None      # it could not run there: it queues here
except TimeoutError as e: P.fail(str(e)); sys.exit(5)
except P.AlreadyWaiting as e: P.fail(str(e)); sys.exit(6)
except OSError as e: P.fail(f"{sys.argv[1]}: {e.strerror}"); sys.exit(127)
sys.exit(code if code >= 0 else 128 - code)
