"""Shared helpers for the PALISADE tools. Python 3.11+, stdlib only."""
import collections, contextlib, ctypes, glob, hashlib, json, os, re, shlex, shutil, signal, subprocess, sys, time, tomllib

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


def run_telling(cmd, tell, timeout, env=None, cwd=ROOT):
    """Like run(), but lines matching `tell` appear at once: a job that waits for its turn must not look like a slow one."""
    import threading
    t0 = time.time(); p = subprocess.Popen(cmd, cwd=cwd, env={**os.environ, **(env or {})}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", start_new_session=True); late = threading.Event()
    k = threading.Timer(timeout, lambda: (late.set(), kill_group(p))); k.daemon = True; k.start(); out = []
    try:
        for l in p.stdout:
            out.append(l)
            if re.search(tell, l): print(f"       {time.strftime('%H:%M')} {l.strip()}", flush=True)
        p.wait()
    except KeyboardInterrupt: kill_group(p); raise
    finally: k.cancel()
    return p.returncode, "".join(out), time.time() - t0, late.is_set()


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


def load1(): return float(os.environ.get("PAL_TEST_LOAD") or os.getloadavg()[0])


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



def unbaked(log):
    """Warn when a run did not find its baked content. True if so."""
    if not re.search(r"no baked item pictures|no baked textures", log): return False
    warn("the baked cache does not fit this source (item pictures or textures missing): run crates/pal_app/scripts/bake.sh, then again"); return True


def app_env():
    """Isolated settings (so the player's own never skew a benchmark), but the cache that crates/pal_app/scripts/bake.sh brings from the box.
    Without it the app generates its content on this Mac and leaves item pictures out, so pictures and timings would be wrong: see unbaked()."""
    home = os.path.join(STATE, "home"); cache, real = os.path.join(home, "cache"), rp("shots", "pal_app", "home", "cache"); os.makedirs(home, exist_ok=True)
    if os.path.isdir(real) and (os.path.islink(cache) or not os.path.lexists(cache)) and os.path.realpath(cache) != os.path.realpath(real):
        tmp = f"{cache}.{os.getpid()}"; os.symlink(real, tmp); os.replace(tmp, cache)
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


def live_tree(): return not re.search(r"/scratchpad/|/Library/Caches/", ROOT + "/")


def mac_cargo(*args, cwd=ROOT, timeout=3600, gate=False, env=None):
    """The ONLY place where a tool may ask for a macOS build or test ("build" or "test" first). Returns like run(). Nothing is compiled here: tools/mac.sh
    compiles on the build box and links here. A build ends with the program's path on the last line; a test runs in the GPU slot. gate=True: the live tree's gate takes the promotion's place in the
    queue, because a whole landing waits for it; private copies stay in the ordinary line. Exit code 5: the slot was not free in time, nothing ran."""
    if gate: return run_telling([os.path.join(cwd, "tools", "mac.sh"), "run", *args[1:]], r"waiting for the GPU slot|waiting: ", timeout, env={**(env or {}), **({"PAL_GPU": "promotion"} if live_tree() and not os.environ.get("PAL_GPU") else {})}, cwd=cwd)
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


WAITS = os.environ.get("PAL_WAITS") or os.path.expanduser("~/.palisade/waits.jsonl")      # one line per job on the box (remote.sh) and per turn on this Mac's GPU


def log_wait(kind, who, wait, run, **more):
    with contextlib.suppress(OSError):
        with open(WAITS, "a") as f: f.write(json.dumps({"when": int(time.time()), "kind": kind, "who": who, "wait": round(wait, 1), "run": round(run, 1), **more}) + "\n")


WINDOW_OK = os.environ.get("PAL_TEST_WINDOW_OK") or os.path.expanduser("~/Library/Caches/Palisade-dev/window_permission.json")      # written by the Director only, never by a tool
NO_WINDOW = {"--headless", "--no-window", "--script", "--headless-shot", "--gpu", "--bake", "--write-icon", "--pad-test", "--clear-cache", "--help", "-h", "--version", "list"}
GAME_FLAGS = {"--bench", "--autoplay", "--play", "--start", "--windowed", "--fullscreen", "--latency", "--windowed-script"}      # a renamed copy of the game is known by these


def _game_window(exe, words):
    b = os.path.basename(exe); f = {w.split("=", 1)[0] for w in words}
    if b == "open": return any("palisade" in w.lower() and ".app" in w for w in words)
    if b.endswith((".sh", ".py")) or b in ("bash", "sh", "zsh", "python3", "Python", "cargo", "ssh", "rsync", "ps", "grep"): return False
    return (b.startswith("pal_app") or bool(f & GAME_FLAGS)) and not f & NO_WINDOW


def opens_window(argv, deep=True):
    """The part of a command (or of a shell script it runs) that would open the game window, or None. Reads scripts roughly; gpu.py also watches what really starts."""
    w = list(argv)
    while w and (re.match(r"\w+=", w[0]) or w[0] in ("do", "then", "else", "if", "while", "!", "{", "env", "exec", "time", "nice", "command", "caffeinate", "timeout", "nohup") or w[0].startswith("-") or re.fullmatch(r"[\d.]+[smh]?", w[0])): w.pop(0)
    if not w: return None
    b = os.path.basename(w[0])
    if b == "gpu.sh": return opens_window(w[1:], deep)
    if b == "mac.sh": return " ".join(w) if "run" in w[1:3] and "pal_app" in w and _game_window("pal_app", w[1:]) else None
    if b in ("green.sh", "batch.sh"): return " ".join(w) if len(w) > 1 and w[1] in ("run", "run-next") and _game_window("pal_app", w[2:]) else None
    if _game_window(w[0], w[1:]): return " ".join(w)
    if not deep: return None
    for i, a in enumerate(w[:4]):
        if b in ("bash", "sh", "zsh") and i and w[i - 1] in ("-c", "-lc"): text = a
        elif a.endswith(".sh") and os.path.isfile(a) and os.path.dirname(os.path.realpath(a)) != rp("tools"):
            with open(a, errors="replace") as f: text = f.read()
        else: continue
        var = {}; rest = " ".join(map(shlex.quote, w[i + 1:]))
        if not rest or re.search(r"\w\s*\(\)\s*\{", text): rest = "--headless"      # what "$@" holds is not known here (a function has its own): then gpu.py judges the program that starts
        for l in re.sub(r"\\\n", " ", text).splitlines():
            if l.lstrip().startswith("#"): continue
            for m in re.finditer(r"""(?:^|[\s;])(\w+)=(?:(["'])(.*?)\2|([^\s;"']+))""", l): var[m[1]] = m[3] if m[2] else m[4]
            l = re.sub(r"\"?\$(?:[@*]|\{@\}|\{\w+\[@\][^}]*\})\"?", lambda m: rest, l)
            for _ in range(3): l = re.sub(r"\$\{?(\w+)\}?", lambda m: var.get(m[1], m[0]), l)
            for part in re.split(r"\$\(|[;|&()`]", l):
                try: p = shlex.split(part, comments=True)
                except ValueError: p = part.replace('"', " ").replace("'", " ").split()
                if p and (hit := opens_window(p, False)): return f"{hit}   (in {os.path.basename(a) if text is not a else 'the command'})"
    return None


def processes_below(pid):
    """{pid: (parent, program, command)} of `pid` and everything started below it. The program is what really runs (ps comm), not what the command line names."""
    def look(*cols): return {int(f[0]): f[1:] for f in (l.split(None, len(cols)) for l in subprocess.run(["ps", "-axo", "pid=," + ",".join(c + "=" for c in cols)], capture_output=True, text=True, errors="replace").stdout.splitlines()) if len(f) == len(cols) + 1}
    line = look("command"); ps = look("ppid", "comm"); out = {}
    for k in ps:
        p, way = k, set()
        while p in ps and p != pid and p not in way: way.add(p); p = int(ps[p][0])
        if p == pid and k in ps: out[k] = (int(ps[k][0]), ps[k][1], line.get(k, [""])[0])
    return out


def window_children(pid, pause=.2):
    """[(pid, command)] of games with a window that run below `pid`. A shell whose arguments name the game is not one (23 Dec, 21:35: such a script was refused), and it must be there in two looks."""
    def look(): return {k: c for k, (_, exe, c) in processes_below(pid).items() if _game_window(exe, (c[len(exe):] if c.startswith(exe) else c.partition(" ")[2]).split())}
    if not (a := look()): return []
    time.sleep(pause); b = look(); return [(k, c) for k, c in b.items() if k in a]


def end_chain(pid, reap=lambda: None):
    """End `pid` and everything below it, and return only when none of it lives. All are halted first and then ended at once: nothing gets the time to start one more program or to go on."""
    def send(k, s):
        with contextlib.suppress(ProcessLookupError, PermissionError): os.kill(k, s)
    seen = []
    while new := [k for k in processes_below(pid) if k not in seen]:
        for k in new: send(k, signal.SIGSTOP); seen.append(k)
    for k in seen: send(k, signal.SIGKILL)
    while reap() is None and _alive(pid) or any(_alive(k) for k in seen if k != pid): time.sleep(.05)


def window_allowed(use=False):
    """(allowed, why not). A person at a terminal may always play. For everything the teams start, the Director's file must name the run (PAL_WINDOW_RUN) and its end, today; it is good for one start."""
    if "CLAUDECODE" not in os.environ and sys.stdin and sys.stdin.isatty(): return True, ""
    d = load_json(WINDOW_OK); name = os.environ.get("PAL_WINDOW_RUN", "")
    if not d: return False, "there is no permission from the Director"
    try: end = time.mktime(time.strptime(d["until"], "%Y-%m-%d %H:%M")); run_ = str(d["run"])
    except (KeyError, TypeError, ValueError): return False, "the permission file is not readable: it needs run and until (2026-12-23 23:30)"
    if time.time() > end: return False, f"the permission for '{run_}' ended at {d['until']}"
    if end - time.time() > 86400: return False, "a permission may not last longer than a day"
    if not name or name != run_: return False, f"the only permitted run is '{run_}' (say which one you are: PAL_WINDOW_RUN)"
    used = load_json(WINDOW_OK + ".used") or {}
    if used.get("run") == run_ and used.get("until") == d["until"] and not _ancestor(used.get("pid", -1)): return False, f"the one permitted run '{run_}' has already been started"
    if use: save_json(WINDOW_OK + ".used", dict(run=run_, until=d["until"], pid=os.getpid()))
    return True, ""


def window_refused(what, use=False):
    """Prints why and returns True when `what` may not open the game window now."""
    ok_, why = window_allowed(use)
    if ok_: return False
    print(col("  REFUSED ", "red") + f"this would open the game window on the owner's screen: {what[:200]}\n          {why}.\n          Without a window: --script, --headless-shot, --headless, or --gpu for GPU times. Never start the game directly to get around this.", file=sys.stderr, flush=True); return True


def gpu_job(what, last=False):
    """Kind of a GPU job for the wait log: draws (a promotion's picture test), bench, batch (one game start for a whole list of pictures), single."""
    if any(os.path.basename(w) == "draws" for w in what): return "draws"
    if last: return "bench"
    return "batch" if any(os.path.basename(w) in ("batch.pal", "batch.py") for w in what) else "single"


def waits(minutes=30, now=None):
    """{"box": {"n", "median", "p90", "longest", "who", "run", "jobs": {kind: n}}, "gpu": ...} in seconds, for jobs that ended in the last `minutes`."""
    now = now or time.time(); rows = {"box": [], "gpu": []}
    try:
        with open(WAITS, "rb") as f: f.seek(max(0, os.path.getsize(WAITS) - 400_000)); lines = f.read().decode(errors="replace").splitlines()
    except OSError: lines = []
    for l in lines:
        try: d = json.loads(l); ok = now - d["when"] <= minutes * 60 and d["kind"] in ("box", "gpu") and d["wait"] >= 0; k = "box 2" if d.get("box") == 2 else d["kind"]
        except (ValueError, KeyError, TypeError): continue
        if ok: rows.setdefault(k, []).append(d)
    out = {}
    for k, r in rows.items():
        r.sort(key=lambda d: d["wait"]); out[k] = dict(n=len(r), median=r[len(r) // 2]["wait"], p90=r[min(len(r) - 1, len(r) * 9 // 10)]["wait"], jobs=dict(collections.Counter(d["job"] for d in r if d.get("job"))), longest=r[-1]["wait"], who=r[-1].get("who", "?"), run=sorted(d.get("run", 0) for d in r)[len(r) // 2]) if r else dict(n=0)
    return out


HOLD = os.environ.get("PAL_TEST_HOLD") or os.path.expanduser("~/.palisade/hold.json")


def hold():
    """The hold that is up now (tools/hold.sh), or None. It ends by itself; a broken file is no hold."""
    d = load_json(HOLD)
    try: return d if d and d["mode"] in ("priority", "quiet") and d["name"] and time.time() < d["until"] < time.time() + 46 * 60 else None
    except (KeyError, TypeError): return None


def hold_text(h): return f"{h['mode']} hold for {h['name']}{' (' + h['why'] + ')' if h.get('why') else ''}, {max(0, h['until'] - time.time()) / 60:.0f} min left"


def held(kind, cmd=()):
    """The hold this job has to wait for, or None. kind: gpu, box, or local (checks and builds on this Mac)."""
    h = hold()
    if not h or os.environ.get("PAL_HOLD") == h["name"]: return None
    if h["mode"] == "quiet": return h
    if kind != "box" or not (list(cmd[:2]) == ["cargo", "run"] or cmd[:1] == ["python"]): return None
    return None if h.get("lanes") and re.search(h["lanes"], os.environ.get("PAL_LANE", "")) else h


def hold_wait(kind, cmd=()):
    told = False
    while h := held(kind, cmd):
        if not told: print(f"       waiting: {hold_text(h)}", file=sys.stderr, flush=True); told = True
        time.sleep(3 if h["mode"] == "priority" else min(15, max(1, h["until"] - time.time())))


GPU_KINDS = {"measure": "0-", "promotion": "0", "second": "0a", "third": "0b", "fourth": "0c", "look": "1", "film": "1f", "bench": "2"}      # sorted as text; the older tools in private copies use 0, 1 and 2


def gpu_kind(what, last=False):
    """measure, promotion, second and third say so themselves (PAL_GPU=measure, with the Director's word; second and third are single places right behind the promotion); a film is known by its name or PAL_GPU=film; everything else is a look."""
    k = os.environ.get("PAL_GPU", "")
    if k in GPU_KINDS: return k
    if _gpu_front(what): return "promotion"
    if last: return "bench"
    return "film" if any(re.search(r"(film|clip)", os.path.basename(w)) for w in what) else "look"


def gpu_team(what):
    """The team's folder in the scratchpad or its Palisade-dev-<name>; PAL_TEAM says it outright. None = not known."""
    if t := os.environ.get("PAL_TEAM"): return t
    for w in [*what, ROOT]:
        if m := re.search(r"/scratchpad/([\w.-]+)/|/Palisade-dev-([\w.-]+)/", w + "/"): return m[1] or m[2]
    return None


class AlreadyWaiting(Exception): pass


def _gpu_front(what):
    """Only the promotion's picture test goes to the front of the queue: draws.rs, started from the candidate copy."""
    green = os.path.realpath(os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev"))
    if (h := hold()) and os.environ.get("PAL_HOLD") == h["name"]: return True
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



def gpu_strays(holder):
    """[(pid, command)] of our Mac programs that run without the slot: they slow down whoever holds it, and make benchmarks worthless."""
    ps = {}
    for l in subprocess.run(["ps", "-axo", "pid=,ppid=,command="], capture_output=True, text=True).stdout.splitlines():
        f = l.split(None, 2)
        if len(f) == 3: ps[int(f[0])] = (int(f[1]), f[2])
    draws = lambda c: "pal_app" not in c or "--headless" not in c.split() or any(w in c for w in ("--gpu", "--script", "--headless-shot"))      # headless matches never draw
    def held(p):
        while p in ps:
            if holder and p == holder["pid"]: return True
            p = ps[p][0]
        return False
    return [(p, c.replace(ROOT + "/", "")) for p, (_, c) in ps.items() if re.match(r"\S*target/mac/(\w+/)?(pal_app|draws|view|pal_app_shot)( |$)", c.replace(ROOT, "")) and not held(p) and draws(c)]


@contextlib.contextmanager
def gpu_slot(wait=1800, say=True, what=None, last=False, far=None, slow=None, only_far=False):
    """One program at a time uses this Mac's GPU: captures, benchmarks, soaks, renderer tests. First come, first served; the promotion's draws test goes to
    the front, but never interrupts; last=True (benchmarks) lets everybody else go first. Raises TimeoutError. A crashed holder or waiter is noticed by its pid. Scripts with their own mkdir loop on the same path still work, but without a place in the queue.
    far: takes the rented Mac if it is free (tools/farmac.py). It is asked first, so that such a job leaves this Mac alone; yields "far" then, "here" otherwise.
    slow: called every 5 minutes of waiting. only_far: never takes this Mac, and nobody who waits for this Mac waits behind it."""
    what = list(what or [os.path.basename(sys.argv[0]), *sys.argv[1:]]); t = nag = time.time(); told = None; qd = GPU_LOCK + ".queue"
    me = {"pid": os.getpid(), "what": shlex.join(what).replace(ROOT + "/", "")[:160], "since": t, "kind": (kind := gpu_kind(what, last)), "team": gpu_team(what), "far": bool(far), "only": only_far, "front": kind in ("measure", "promotion")}; ticket = f"{GPU_KINDS[kind]}-{time.time_ns():020d}-{os.getpid()}"; mine = os.path.join(qd, ticket)
    try:
        with open(GPU_LOCK + "/pid") as f: nested = _ancestor(int(f.read()))
    except (OSError, ValueError): nested = False
    if nested: yield "here"; return
    if me["team"] and not me["front"] and (w := next((x for x in gpu_queue()[1] if x.get("team") == me["team"]), None)): raise AlreadyWaiting(f"{me['team']} already has a job waiting: {w['what'][:100]} (process {w['pid']}). One at a time: put several pictures into one script (crates/pal_app/scripts/batch.py), or come back when it has run")
    os.makedirs(qd, exist_ok=True); tmp = os.path.join(qd, "." + ticket)
    with open(tmp, "w") as f: json.dump(me, f)
    os.replace(tmp, mine)
    try:
        while True:
            if held("gpu"): t0 = time.time(); hold_wait("gpu"); t += time.time() - t0      # the time limit does not run meanwhile
            holder, q = gpu_queue(); ahead = [x for x in q if x["ticket"] < ticket]
            if far and not any(x.get("far") for x in ahead) and far():      # first come, first served there too
                with contextlib.suppress(OSError): os.unlink(mine)
                got = time.time()
                try: yield "far"; return
                finally: log_wait("gpu", me["what"][:60], got - t, time.time() - got, job="rented Mac")
            if not only_far: ahead = [x for x in ahead if not x.get("only")]
            if not ahead and not only_far:
                try: os.mkdir(GPU_LOCK); break
                except FileExistsError: pass
                try:
                    with open(GPU_LOCK + "/pid") as f: pid = int(f.read())
                    if not _alive(pid): shutil.rmtree(GPU_LOCK, ignore_errors=True); continue
                except (OSError, ValueError):       # no pid yet: the holder is just starting, or died in between
                    try:
                        if time.time() - os.path.getmtime(GPU_LOCK) > 60: shutil.rmtree(GPU_LOCK, ignore_errors=True)
                    except OSError: continue
            if time.time() - t > wait: raise TimeoutError(f"waited {wait / 60:.0f} min for the rented Mac" if only_far else f"waited {wait / 60:.0f} min for the GPU slot; it is held by {holder['what'] if holder else 'someone'} (process {holder['pid'] if holder else '?'}), {len(ahead)} ahead")
            if slow and time.time() - nag > 300: nag = time.time(); slow()
            now = (holder and holder["pid"], len(ahead))
            if say and only_far and told is None: print("       waiting for a place on the rented Mac", file=sys.stderr, flush=True); told = now
            if say and not only_far and now != told and holder: print(f"       waiting for the GPU slot: {len(ahead)} ahead, held for {(time.time() - holder['since']) / 60:.0f} min by {holder['what'][:90]}", file=sys.stderr, flush=True); told = now
            time.sleep(.3 if not ahead else 1 if len(ahead) < 3 else 4)      # twenty waiting jobs that look three times a second cost the owner's Mac a quarter of a processor
        got = time.time()
        try:
            with open(GPU_LOCK + "/pid", "w") as f: f.write(str(os.getpid()))
            with open(GPU_LOCK + "/info", "w") as f: json.dump({**me, "since": time.time()}, f)
            with contextlib.suppress(OSError): os.unlink(mine)
            yield "here"
        finally: shutil.rmtree(GPU_LOCK, ignore_errors=True); log_wait("gpu", me["what"][:60], got - t, time.time() - got, job=gpu_job(what, last))
    finally:
        with contextlib.suppress(OSError): os.unlink(mine)
