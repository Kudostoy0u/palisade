"""Shared helpers for the PALISADE tools. Python 3.11+, stdlib only."""
import contextlib, ctypes, glob, hashlib, json, os, re, shlex, shutil, signal, subprocess, sys, time, tomllib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# $PAL_TOOLS_OUT redirects everything the tools write (their own tests use it).
_out = os.environ.get("PAL_TOOLS_OUT")
STATE = os.path.join(_out or os.path.join(ROOT, "target"), "tools")     # disposable: stamps, logs
QA = os.path.join(_out or ROOT, "qa")                                   # kept: baselines, goldens, history
SHOTS = os.path.join(_out or ROOT, "shots", "regression")
DISK_MIN_GB, DISK_WARN_GB = 4.0, 7.0                    # ORG.md: stop everything under 4 GB
_tty = sys.stdout.isatty()


def col(s, c):
    return f"\033[{dict(red=31, green=32, yellow=33, blue=34, dim=2, bold=1)[c]}m{s}\033[0m" if _tty else str(s)


def ok(s): print(col("  ok   ", "green") + str(s))
def warn(s): print(col("  warn ", "yellow") + str(s))
def fail(s): print(col("  FAIL ", "red") + str(s))
def info(s): print("       " + str(s))
def head(s): print(col(f"== {s}", "bold"), flush=True)


def rel(p): return os.path.relpath(p, ROOT)
def rp(*p): return os.path.join(ROOT, *p)


def free_gb(): return shutil.disk_usage(ROOT).free / 1e9


def disk_guard():
    """Exit 3 when free space is below the studio floor."""
    g = free_gb()
    if g < DISK_MIN_GB:
        fail(f"only {g:.1f} GB free (< {DISK_MIN_GB:.0f}); ORG.md says stop and report. Prune shots/ first.")
        sys.exit(3)
    if g < DISK_WARN_GB:
        warn(f"disk is low: {g:.1f} GB free")
    return g


def crates():
    """{name: {dir, deps(local), has_bin}} from the manifests (no cargo call, no lock)."""
    out = {}
    for t in sorted(glob.glob(rp("crates", "*", "Cargo.toml"))):
        try:
            with open(t, "rb") as f: m = tomllib.load(f)
        except (OSError, tomllib.TOMLDecodeError):
            out[os.path.basename(os.path.dirname(t))] = dict(dir=os.path.dirname(t), deps=[], broken=True); continue
        deps = [d for tab in (m, *m.get("target", {}).values()) for sec in ("dependencies", "dev-dependencies") for d in tab.get(sec, {}) if d.startswith("pal_")]
        out[m["package"]["name"]] = dict(dir=os.path.dirname(t), deps=sorted(set(deps)), broken=False)
    return out


def topo(cr):
    seen, order = set(), []
    def go(n):
        if n in seen or n not in cr: return
        seen.add(n)
        for d in cr[n]["deps"]: go(d)
        order.append(n)
    for n in sorted(cr): go(n)
    return order


def source_files(d):
    out = []
    for base, dirs, files in os.walk(d):
        dirs[:] = sorted(x for x in dirs if x not in ("target", "shots") and not x.startswith("."))
        out += [os.path.join(base, f) for f in sorted(files) if not f.startswith(".") and not f.endswith(".png")]
    return out


def fingerprint(name, cr, _memo=None):
    """Content hash of a crate and everything local it depends on."""
    memo = {} if _memo is None else _memo
    def own(n):
        if n not in memo:
            h = hashlib.sha256()
            for f in source_files(cr[n]["dir"]):
                h.update(rel(f).encode())
                try:
                    with open(f, "rb") as fh: h.update(fh.read())
                except OSError: pass
            memo[n] = h.hexdigest()
        return memo[n]
    seen, stack = set(), [name]
    while stack:
        n = stack.pop()
        if n in seen or n not in cr: continue
        seen.add(n); stack += cr[n]["deps"]
    return hashlib.sha256("".join(own(n) for n in sorted(seen)).encode()).hexdigest()[:16]


def load_json(p, default=None):
    try:
        with open(p) as f: return json.load(f)
    except (OSError, ValueError): return default


def save_json(p, d):
    os.makedirs(os.path.dirname(p), exist_ok=True)
    tmp = f"{p}.{os.getpid()}.tmp"
    with open(tmp, "w") as f: json.dump(d, f, indent=1, sort_keys=True); f.write("\n")
    os.replace(tmp, p)


def run(cmd, timeout=None, env=None, cwd=ROOT, stream=False):
    """Run in its own process group; on timeout kill only that group. Returns (code, output, seconds, timed_out)."""
    t0 = time.time()
    p = subprocess.Popen(cmd, cwd=cwd, env={**os.environ, **(env or {})}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         text=True, errors="replace", start_new_session=True)
    try:
        out, _ = p.communicate(timeout=timeout); to = False
    except subprocess.TimeoutExpired:
        kill_group(p); out, _ = p.communicate(); to = True
    except KeyboardInterrupt:
        kill_group(p); raise
    if stream: print(out, end="")
    return p.returncode, out, time.time() - t0, to


def kill_group(p):
    for s, wait in ((signal.SIGTERM, 5), (signal.SIGKILL, 5)):
        try: os.killpg(p.pid, s)
        except ProcessLookupError: return
        try: p.wait(wait); return
        except subprocess.TimeoutExpired: pass


def sh(cmd, timeout=20):
    try: return subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, errors="replace").stdout.strip()
    except (OSError, subprocess.SubprocessError): return ""


def cargo_busy():
    """Number of cargo/rustc processes on the machine (ours and other agents')."""
    names = [os.path.basename(x.strip()) for x in sh(["ps", "-Axo", "comm="]).splitlines()]
    return sum(n in ("cargo", "rustc", "clippy-driver") for n in names)


def load1(): return os.getloadavg()[0]


def machine_id(): return f'{sh(["sysctl", "-n", "hw.model"])}/{sh(["sysctl", "-n", "machdep.cpu.brand_string"])}'


def thermal_limited():
    """True when macOS reports a CPU speed limit or a thermal warning level."""
    m = re.search(r"CPU_Speed_Limit\s*=\s*(\d+)", sh(["pmset", "-g", "therm"]))
    return bool(m and int(m.group(1)) < 100)


# --- physical footprint (what Activity Monitor shows; includes Metal allocations, unlike RSS) ---
class _RUsage(ctypes.Structure):
    _fields_ = [("uuid", ctypes.c_uint8 * 16)] + [(n, ctypes.c_uint64) for n in (
        "user_time", "system_time", "pkg_idle_wkups", "interrupt_wkups", "pageins", "wired_size", "resident_size",
        "phys_footprint", "start_abstime", "exit_abstime")]


def proc_usage(pid):
    """(footprint_mb, cpu_time_raw) or None if the process is gone."""
    try: lib = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
    except OSError: return None
    u = _RUsage()
    if lib.proc_pid_rusage(ctypes.c_int(pid), ctypes.c_int(0), ctypes.byref(u)) != 0: return None
    return u.phys_footprint / 1e6, u.user_time + u.system_time


# --- pal_app command lines live in one file so an Integration change needs one edit ---
def app_cli(): return load_json(rp("tools", "app_cli.json"))


def app_args(mode, **kw):
    """Expand a command template. $PAL_APP replaces the binary (tests)."""
    c = app_cli()
    exe = shlex.split(os.environ.get("PAL_APP", "")) or [APP or rp(c["binary"])]
    return exe + [a.format(**kw) for a in c[mode]]


def app_env():
    """Isolated settings (so the player's own never skew a benchmark), but the shared asset cache when there is one."""
    home = os.path.join(STATE, "home"); cache, real = os.path.join(home, "cache"), os.path.expanduser("~/Library/Caches/Palisade")
    os.makedirs(home, exist_ok=True)
    if os.path.isdir(real) and not os.path.lexists(cache): os.symlink(real, cache)
    return {"PALISADE_HOME": home, "RUST_BACKTRACE": "1"}


def last_json(text):
    """The last JSON object printed in `text` (single or multi line), or None."""
    dec = json.JSONDecoder()
    for m in reversed(list(re.finditer(r"^\s*\{", text, re.M))):
        try: d, _ = dec.raw_decode(text[m.end() - 1:])
        except ValueError: continue
        if isinstance(d, dict): return d
    return None


def app_ready():
    """None if pal_app can be driven, else the reason it cannot. Reads the source, builds nothing."""
    if os.environ.get("PAL_APP"): return None
    d, src = rp("crates", "pal_app", "src"), ""
    for f in source_files(d):
        try:
            with open(f, errors="replace") as fh: src += fh.read()
        except OSError: pass
    if len(src) < 400: return "pal_app is still the empty stub"
    try:
        with open(os.path.join(d, "lib.rs")) as fh: mods = re.findall(r"^\s*(?:pub )?mod (\w+);", fh.read(), re.M)
    except OSError: mods = []
    gone = [m for m in mods if not os.path.exists(os.path.join(d, m + ".rs")) and not os.path.isdir(os.path.join(d, m))]
    if gone: return f"pal_app is under construction (modules not written yet: {' '.join(gone)})"
    c = app_cli(); used = [a for k in ("bench", "shot", "soak") for a in c[k]] + [a for v in c["bench_scenarios"].values() for a in v]
    missing = sorted({a for a in used if a.startswith("--") and f'"{a}"' not in src})
    return f"pal_app does not know {' '.join(missing)}; fix tools/app_cli.json" if missing else None


APP = None        # the program build_app() made; its path is never shared with a build that has other features


def mac_cargo(*args, cwd=ROOT, timeout=3600):
    """The ONLY place where a tool may ask for a macOS build or test ("build" or "test" first). Returns like run(). Nothing is compiled here: tools/mac.sh
    compiles on the build box and links here. A build ends with the program's path on the last line; a test runs in the GPU slot."""
    return run([os.path.join(cwd, "tools", "mac.sh"), {"build": "build", "test": "run"}[args[0]], *args[1:]], timeout=timeout, cwd=cwd)


def build_app():
    """Build the release app; app_args() then starts exactly that program. Returns None or an error string."""
    global APP
    if os.environ.get("PAL_APP"): return None
    disk_guard(); code, out, _, to = mac_cargo("build", "-p", "pal_app")
    if code == 0 and not to and os.access(path := (out.split("\n")[-2:] or [""])[0].strip(), os.X_OK): APP = path; return None
    return "timed out" if to else "\n".join([l for l in out.splitlines() if re.search(r"error|not running|no build|STOPPED", l)][:12] or out.splitlines()[-6:])


GPU_LOCK = os.path.join(os.environ.get("TMPDIR") or "/tmp", "palisade-shots.lock")      # the lock pal_app's shots.sh already uses: one slot for everybody


def _ancestor(pid):
    """Is `pid` this process or one of its parents? Then the slot is already ours (a tool that calls another tool)."""
    p = os.getpid()
    while p > 1:
        if p == pid: return True
        r = subprocess.run(["ps", "-o", "ppid=", "-p", str(p)], capture_output=True, text=True).stdout.strip()
        if not r.isdigit(): return False
        p = int(r)
    return False


def _alive(pid):
    try: os.kill(pid, 0); return True
    except PermissionError: return True
    except (OSError, OverflowError): return False


def _gpu_front(what):
    """Only the promotion's picture test goes to the front of the queue: draws.rs, started from the candidate copy."""
    green = os.path.realpath(os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev"))
    return os.path.realpath(ROOT) == os.path.join(green, "next") and any(os.path.basename(w) == "draws" for w in what)


def _gpu_read(p):
    try:
        with open(p) as f: d = json.load(f)
        return d if isinstance(d, dict) and isinstance(d.get("pid"), int) else None
    except (OSError, ValueError): return None


def gpu_queue():
    """(holder or None, [waiting, next one first]); each is {"pid", "what", "since", "front"}. Tickets of programs that are gone are skipped."""
    holder = _gpu_read(GPU_LOCK + "/info")
    if not holder:
        try:        # taken by a script with its own mkdir loop: it leaves only a pid
            with open(GPU_LOCK + "/pid") as f: pid = int(f.read())
            what = subprocess.run(["ps", "-o", "command=", "-p", str(pid)], capture_output=True, text=True).stdout.strip(); holder = {"pid": pid, "what": what.replace(ROOT + "/", "")[:160], "since": os.path.getmtime(GPU_LOCK), "front": False} if what else None
        except (OSError, ValueError): pass
    try: names = sorted(n for n in os.listdir(GPU_LOCK + ".queue") if not n.startswith("."))
    except OSError: names = []
    q = [(n, _gpu_read(os.path.join(GPU_LOCK + ".queue", n))) for n in names]
    return holder, [{**d, "ticket": n} for n, d in q if d and _alive(d["pid"])]


@contextlib.contextmanager
def gpu_slot(wait=1800, say=True, what=None):
    """One program at a time uses this Mac's GPU: captures, benchmarks, soaks, renderer tests. First come, first served; the promotion's draws test goes to
    the front, but never interrupts. Raises TimeoutError. A crashed holder or waiter is noticed by its pid. Scripts with their own mkdir loop on the same path still work, but without a place in the queue."""
    what = list(what or [os.path.basename(sys.argv[0]), *sys.argv[1:]]); t = time.time(); told = None; qd = GPU_LOCK + ".queue"
    me = {"pid": os.getpid(), "what": shlex.join(what).replace(ROOT + "/", "")[:160], "since": t, "front": _gpu_front(what)}; ticket = f"{0 if me['front'] else 1}-{time.time_ns():020d}-{os.getpid()}"; mine = os.path.join(qd, ticket)
    try:
        with open(GPU_LOCK + "/pid") as f: nested = _ancestor(int(f.read()))
    except (OSError, ValueError): nested = False
    if nested: yield; return
    os.makedirs(qd, exist_ok=True); tmp = os.path.join(qd, "." + ticket)
    with open(tmp, "w") as f: json.dump(me, f)
    os.replace(tmp, mine)
    try:
        while True:
            holder, q = gpu_queue(); ahead = [x for x in q if x["ticket"] < ticket]
            if not ahead:
                try: os.mkdir(GPU_LOCK); break
                except FileExistsError: pass
                try:
                    with open(GPU_LOCK + "/pid") as f: pid = int(f.read())
                    if not _alive(pid): shutil.rmtree(GPU_LOCK, ignore_errors=True); continue
                except (OSError, ValueError):       # no pid yet: the holder is just starting, or died in between
                    try:
                        if time.time() - os.path.getmtime(GPU_LOCK) > 60: shutil.rmtree(GPU_LOCK, ignore_errors=True)
                    except OSError: continue
            if time.time() - t > wait: raise TimeoutError(f"waited {wait / 60:.0f} min for the GPU slot; it is held by {holder['what'] if holder else 'someone'} (process {holder['pid'] if holder else '?'}), {len(ahead)} ahead")
            now = (holder and holder["pid"], len(ahead))
            if say and now != told and holder: print(f"       waiting for the GPU slot: {len(ahead)} ahead, held for {(time.time() - holder['since']) / 60:.0f} min by {holder['what'][:90]}", file=sys.stderr, flush=True); told = now
            time.sleep(.3)
        try:
            with open(GPU_LOCK + "/pid", "w") as f: f.write(str(os.getpid()))
            with open(GPU_LOCK + "/info", "w") as f: json.dump({**me, "since": time.time()}, f)
            with contextlib.suppress(OSError): os.unlink(mine)
            yield
        finally: shutil.rmtree(GPU_LOCK, ignore_errors=True)
    finally:
        with contextlib.suppress(OSError): os.unlink(mine)
