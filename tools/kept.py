#!/usr/bin/env python3
"""Test results that still hold: a crate whose own files and those of everything it is built from have not changed since a green run is not tested again; the output of that run is shown instead.
  tools/kept.py --list [TREE]              here or on the box, compiles nothing: which crates have which key; with --since OTHER_TREE only those whose tests the difference touches
  kept.py [--keep] CRATE -- COMMAND ...    ON THE BUILD BOX: runs the command (tests of CRATE). Green: its output is stored under the key. With --keep a stored output is printed and nothing runs
tools/test_all.py does the same for each test program of a release: it always stores, and reads only with --keep.
The key holds: every file of the crate; of the crates it is built from (normal, test and optional ones, and files it includes by path) everything but their tests and examples; Cargo.lock, the workspace's
Cargo.toml, the compiler and the command. Only green results are stored, so a red test always runs again. Store: /work/kept on the box, results older than a day are removed. A new box starts empty."""
import argparse, glob, hashlib, os, re, subprocess, sys, time, tomllib

STORE = os.environ.get("PAL_KEPT", "/work/kept"); DAY = 86400
BESIDE = ("tests", "examples", "benches")      # of a crate that others are built from: nobody else sees these


def files(d, beside=False):
    """The crate's files, without built things and, unless `beside`, without what only its own tests use."""
    for at, ds, fs in os.walk(d):
        top = os.path.relpath(at, d); ds[:] = sorted(x for x in ds if x not in ("target", "shots", "__pycache__") and x[0] != "." and (beside or top != "." or x not in BESIDE))
        for f in sorted(fs):
            if f[0] != "." and not f.endswith((".orig", ".rej", ".pyc")): yield os.path.join(at, f)


class Tree:
    def __init__(self, root):
        self.root = root; self.crates = sorted(os.path.basename(os.path.dirname(p)) for p in glob.glob(glob.escape(root) + "/crates/*/Cargo.toml")); self.sums = {}; self.beside = {}; self.uses = {c: self.built_from(c) for c in self.crates}
        h = hashlib.sha256()
        for f in ("Cargo.toml", "Cargo.lock", ".cargo/config.toml", "rust-toolchain.toml"):
            if os.path.exists(f"{root}/{f}"):
                with open(f"{root}/{f}", "rb") as x: h.update(f.encode() + b"\0" + x.read())
        self.common = h.hexdigest()

    def built_from(self, c):
        """(crates of the build, crates of its tests only)"""
        with open(f"{self.root}/crates/{c}/Cargo.toml", "rb") as f: m = tomllib.load(f)
        parts = [m, *m.get("target", {}).values()]; name = lambda k, v: v.get("package") or (os.path.basename(v["path"].rstrip("/")) if "path" in v else k) if isinstance(v, dict) else k
        of = lambda kinds: {name(k, v) for p in parts for kind in kinds for k, v in p.get(kind, {}).items()} & set(self.crates); normal, own = of(("dependencies", "build-dependencies")), of(("dev-dependencies",))
        for p in files(f"{self.root}/crates/{c}", True):      # #[path = "../../pal_sim/src/x.rs"], include_str!("../../pal_ui/..."): that file alone counts; a folder, a name put together at run time, or a file with modules of its own: its whole crate
            if not p.endswith(".rs"): continue
            with open(p, errors="replace") as f: t = f.read()
            test = os.path.relpath(p, f"{self.root}/crates/{c}").split("/")[0] in BESIDE
            for rest, x in re.findall(r'"[^"\n]*?((?:\.\./)+(pal_\w+)[^"\n]*)"', t):
                q = [os.path.normpath(os.path.join(at, rest)) for at in (os.path.dirname(p), f"{self.root}/crates/{c}")]; q = next((x for x in q if os.path.isfile(x)), q[0]); alone = False
                if x == c or x not in self.crates: continue
                if os.path.isfile(q):
                    with open(q, errors="replace") as f: alone = not re.search(r"^\s*(pub(\([^)]*\))? )?mod \w+;", f.read(), re.M)
                if alone: self.beside.setdefault((c, test), set()).add(q)
                else: (own if test else normal).add(x)
        return normal - {c}, own - {c}

    def closure(self, c):
        """Every crate whose files can change a test of c."""
        r, todo = set(), list(self.uses[c][0] | self.uses[c][1])
        while todo:
            x = todo.pop()
            if x not in r: r.add(x); todo += self.uses[x][0]
        return r - {c}

    def sum(self, c, own):
        if (c, own) not in self.sums:
            h = hashlib.sha256(); d = f"{self.root}/crates/{c}"
            for p in files(d, own):
                with open(p, "rb") as f: b = f.read()
                h.update(f"{os.path.relpath(p, d)}\0{len(b)}\0".encode() + b)
            for q in sorted(self.beside.get((c, False), set()) | (self.beside.get((c, True), set()) if own else set())):
                with open(q, "rb") as f: h.update(os.path.relpath(q, self.root).encode() + b"\0" + f.read())
            self.sums[(c, own)] = h.hexdigest()
        return self.sums[(c, own)]

    def key(self, c, *more):
        t = [self.common, c, self.sum(c, True), *(f"{x} {self.sum(x, False)}" for x in sorted(self.closure(c))), *map(str, more)]; return hashlib.sha256("\n".join(t).encode()).hexdigest()[:24]


def compiler():
    try: return subprocess.run(["rustc", "-V"], capture_output=True, text=True).stdout.strip()
    except OSError: return ""


def load(key):
    """(output, when) of a green run, or None"""
    p = f"{STORE}/{key}"
    try:
        with open(p) as f: return f.read(), os.path.getmtime(p)
    except OSError: return None


def save(key, text):
    try:
        os.makedirs(STORE, exist_ok=True)
        for f in os.listdir(STORE):
            if time.time() - os.path.getmtime(f"{STORE}/{f}") > DAY: os.remove(f"{STORE}/{f}")
        with open(f"{STORE}/.{key}.{os.getpid()}", "w") as f: f.write(text)
        os.replace(f"{STORE}/.{key}.{os.getpid()}", f"{STORE}/{key}")
    except OSError as e: print(f"kept.py: result not stored: {e}", file=sys.stderr)


def touched(new, old):
    """Crates whose tests the difference between two trees can change."""
    a, b = Tree(new), Tree(old); return [c for c in a.crates if c not in b.crates or a.key(c) != b.key(c)]


def main():
    if "--list" in sys.argv:
        ap = argparse.ArgumentParser(); ap.add_argument("--list", action="store_true"); ap.add_argument("--since"); ap.add_argument("tree", nargs="?", default=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); a = ap.parse_args(); t = Tree(os.path.abspath(a.tree))
        if a.since: x = touched(a.tree, a.since); print(f"{len(x)} of {len(t.crates)} crates to test: {' '.join(x) or 'none'}"); return 0
        for c in t.crates: print(f"{t.key(c)}  {c:<14} built from {' '.join(sorted(t.closure(c))) or 'nothing of ours'}")
        return 0
    if "--" not in sys.argv or sys.argv[1] in ("-h", "--help"): print(__doc__); return 0 if sys.argv[1:2] in (["-h"], ["--help"]) else 2
    i = sys.argv.index("--"); head, cmd = sys.argv[1:i], sys.argv[i + 1:]; keep = "--keep" in head; crate = [x for x in head if x != "--keep"][0]
    if sys.platform == "darwin" and STORE.startswith("/work"): print("kept.py runs tests, so it works on the build box only: tools/remote.sh python3 tools/kept.py ..."); return 2
    key = Tree(os.getcwd()).key(crate, compiler(), *cmd); old = load(key) if keep else None
    if old: print(f"{old[0]}\nkept: {crate} has not changed since this run at {time.strftime('%H:%M', time.gmtime(old[1]))} UTC (key {key})"); return 0
    p = subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace"); out = []
    for l in p.stdout: out.append(l); print(l, end="", flush=True)
    if p.wait() == 0: save(key, "".join(out))
    return p.returncode if p.returncode >= 0 else 128 - p.returncode


if __name__ == "__main__": sys.exit(main())
