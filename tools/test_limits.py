"""What tests demand now against the last promoted copy: changed numbers, tests that are gone, tests newly ignored.
  python3 tools/test_limits.py [NEW_TREE [OLD_TREE]]     default: this tree against ~/Library/Caches/Palisade-dev/good
Finds numbers in asserts and comparisons of test code (helpers of tests too), and constants a test checks against, wherever in the workspace they stand.
Whoever widens a limit needs QA's yes and one line beside the number, on the same line or the one above:      // limit: why it had to change, QA yes
Exit 1 when a widened limit, a gone test or a newly ignored one lacks that line (for a gone or ignored test: the line `// limit: test NAME ...` in its crate)."""
import difflib, glob, hashlib, os, pickle, re, sys

NUM = r"(?<![\w.])\d[\d_]*(?:\.\d[\d_]*)?(?:e-?\d+)?(?:_?[fiu](?:8|16|32|64|size))?(?![\w])"
CONST = re.compile(r"\b(?:const|static)\s+([A-Z][A-Z0-9_]*)\s*:[^=;]*=\s*([^;]+);")
OK = re.compile(r"//.*\blimit:.*\bQA\b", re.I)


def blank(s):
    """The source with comments and the text in strings replaced by spaces, so that positions stay."""
    def f(m): return m[0] if m[0][0] == "'" else re.sub(r"[^\n]", " ", m[0])
    return re.sub(r"//[^\n]*|/\*.*?\*/|r#\".*?\"#|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])'", f, s, flags=re.S)


def close(s, i, a="(", b=")"):
    d = 0
    for k in range(i, len(s)):
        if s[k] == a: d += 1
        elif s[k] == b:
            d -= 1
            if d == 0: return k + 1
    return len(s)


def remember(what, d, tool, make):
    """The result of make() for the source folder d, kept in target/tools/memo until a file there (name, size, time) or the tool changes: reading everything again at every check cost this laptop seconds each time."""
    sig = [what, d, os.stat(tool).st_mtime_ns]
    for a, ds, fs in os.walk(d):
        ds[:] = sorted(x for x in ds if x not in ("target", "shots") and x[0] != ".")
        for f in sorted(fs):
            try: s = os.stat(os.path.join(a, f)); sig.append((a, f, s.st_size, s.st_mtime_ns))
            except OSError: pass
    m = os.path.join(os.environ.get("PAL_TOOLS_OUT") or os.path.join(os.path.dirname(os.path.dirname(os.path.realpath(__file__))), "target"), "tools", "memo"); sig = hashlib.blake2b(repr(sig).encode(), digest_size=16).digest(); p = os.path.join(m, hashlib.blake2b(f"{what} {d}".encode(), digest_size=10).hexdigest())
    try:
        with open(p, "rb") as f:
            if f.read(16) == sig: return pickle.load(f)
    except (OSError, EOFError, ValueError, pickle.UnpicklingError): pass
    r = make()
    try:
        os.makedirs(m, exist_ok=True); q = f"{p}.{os.getpid()}"
        with open(q, "wb") as f: f.write(sig); pickle.dump(r, f, -1)
        os.replace(q, p)
    except OSError: pass
    return r


def tests(tree):
    """{crate: ({test: ignored}, {file: (source, blanked, start of the test code)}, {constant: (value, file, position)})}"""
    return {os.path.basename(c.rstrip("/")): remember("tests", c, __file__, lambda: crate_tests(tree, c)) for c in sorted(glob.glob(tree + "/crates/*/"))}


def crate_tests(tree, c):
        t, src, con = {}, {}, {}
        for f in sorted(glob.glob(c + "src/**/*.rs", recursive=True) + glob.glob(c + "tests/**/*.rs", recursive=True)):
            try: s = open(f, errors="replace").read()
            except OSError: continue
            b = blank(s); k = os.path.relpath(f, tree)
            for m in CONST.finditer(b): con.setdefault(m[1], (" ".join(s[m.start(2):m.end(2)].split()), k, m.start(2)))
            start = 0 if "/tests/" in k else b.find("#[cfg(test)]")
            if start < 0: continue
            src[k] = (s, b, start)
            for m in re.finditer(r"((?:#\[[^\]]*\]\s*)*)(?:pub\s+)?fn\s+(\w+)\s*\(\s*\)", b[start:]):
                if re.search(r"#\[test\]", m[1]): t[m[2]] = "#[ignore" in m[1]
        return t, src, con


def demands(s, b, start):
    """[(text, position)]: every assert, and every other comparison with a number, in the test code."""
    out, used = [], []
    for m in re.finditer(r"\b(?:debug_)?assert\w*!\s*\(", b[start:]):
        i = start + m.start(); e = close(b, start + m.end() - 1); out.append((b[i:e], i)); used.append((i, e))
    for m in re.finditer(r"[\w.()\[\]]+\s*[<>]=?\s*" + NUM, b[start:]):
        i = start + m.start()
        # outside an assert only what leads to a failure: if ms > 240 { panic!(..) }, and there `>` 240 lets more pass when it grows: no judgement
        if not any(a <= i < e for a, e in used) and re.search(r"panic!|\.push\(|\bfail|\bbad\b|return", b[i:i + 160]): out.append(("if " + m[0], i))
    return [(re.sub(r"\s+", " ", t), i) for t, i in sorted(out, key=lambda x: x[1])]


def val(x): return float(re.sub(r"_?[fiu](8|16|32|64|size)$", "", x).replace("_", ""))


def wider(text, at, old, new):
    """Does the change at `at` in text let more pass? None when the text does not say."""
    if old == new or text.startswith("if "): return None
    before = re.search(r"([<>])=?\s*(?:\(|-)?\s*$", text[:at]); after = re.match(r"[\w.]+\s*([<>])", text[at:])
    op = before[1] if before else {"<": ">", ">": "<"}.get(after[1]) if after else None
    return None if op is None else (new > old) == (op == "<")


def line(s, i): return s.count("\n", 0, i) + 1
def excused(s, i): L = s.splitlines(); n = line(s, i) - 1; return any(OK.search(x) for x in L[max(0, n - 1):n + 1])


def compare(old, new, only=None):
    """[(what, crate, where, text, needs a reason and has none)]"""
    A, B, out = tests(old), tests(new), []; word = {True: "WIDER", False: "tighter", None: "changed"}
    def anyconst(T, crate, name): return T.get(crate, ({}, {}, {}))[2].get(name) or next((T[c][2][name] for c in sorted(T) if name in T[c][2]), None)
    for c in sorted((set(A) | set(B)) & (only or set(A) | set(B))):
        ta, sa, _ = A.get(c, ({}, {}, {})); tb, sb, _ = B.get(c, ({}, {}, {})); allb = "\n".join(x[0] for x in sb.values())
        said = lambda n: re.search(r"//.*\blimit:.*\b" + n + r"\b.*\bQA\b", allb, re.I) is not None
        for n in sorted(set(ta) - set(tb)): out.append(("GONE", c, "", f"test {n}", not said(n)))
        for n in sorted(tb):
            if tb[n] and not ta.get(n, False): out.append(("IGNORED", c, "", f"test {n}" + ("" if n in ta else " (new)"), n in ta and not said(n)))
        names = {}; asked = lambda tree, S: remember("demands", f"{tree}/crates/{c}/", __file__, lambda: {k: demands(*v) for k, v in S.items()}); da, db = asked(old, sa), asked(new, sb)
        for k, (s, b, st) in sb.items():
            new_d = db[k]
            for t, i in new_d:
                for m in re.finditer(r"\b[A-Z][A-Z0-9_]{2,}\b", t): names.setdefault(m[0], []).append((t, m.start()))
            if k not in sa or sa[k][0] == s: continue
            old_d = da[k]; norm = lambda t: re.sub(NUM, "#", t); x, y = [norm(t) for t, _ in old_d], [norm(t) for t, _ in new_d]
            for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, x, y, autojunk=False).get_opcodes():
                if tag != "equal": continue
                for (t0, _), (t1, p1) in zip(old_d[i1:i2], new_d[j1:j2]):
                    for u, v in zip(re.finditer(NUM, t0), re.finditer(NUM, t1)):
                        if val(u[0]) == val(v[0]): continue
                        w = wider(t1, v.start(), val(u[0]), val(v[0])); out.append((word[w], c, f"{k}:{line(s, p1)}", f"{u[0]} -> {v[0]} in {t1[:110]}", w is not False and not excused(s, p1)))
            # local limits: let max = 240.0; ... assert!(ms < max)
            loc = lambda q: {m[1]: (m[2], m.start(2)) for m in re.finditer(r"\blet\s+(\w+)(?:\s*:\s*\w+)?\s*=\s*(" + NUM + r")\s*;", q[1][q[2]:])}
            l0, l1 = loc(sa[k]), loc((s, b, st))
            for n in sorted(set(l0) & set(l1)):
                if val(l0[n][0]) != val(l1[n][0]) and (u := [(t, m.start()) for t, _ in new_d for m in re.finditer(r"\b" + n + r"\b", t)]):
                    w = wider(*u[0], val(l0[n][0]), val(l1[n][0])); p = st + l1[n][1]; out.append((word[w], c, f"{k}:{line(s, p)}", f"{n} = {l0[n][0]} -> {l1[n][0]}, checked in {u[0][0][:90]}", w is not False and not excused(s, p)))
        for n, uses in sorted(names.items()):
            a, z = anyconst(A, c, n), anyconst(B, c, n)
            if not a or not z or a[0] == z[0] or re.search(r"[\[{&]", a[0] + z[0]) or a[1].split("/")[1] != z[1].split("/")[1]: continue      # lists are content, not limits
            n0, n1 = re.findall(NUM, a[0]), re.findall(NUM, z[0]); w = wider(*uses[0], val(n0[0]), val(n1[0])) if len(n0) == len(n1) == 1 else None
            s = open(os.path.join(new, z[1]), errors="replace").read(); out.append((word[w], c, f"{z[1]}:{line(s, z[2])}", f"{n} = {a[0][:50]} -> {z[0][:50]}, checked in {uses[0][0][:90]}", w is not False and not excused(s, z[2])))
        # constants a test only repeats by value, or names in a comment (VFX, 23 Dec: CROWDED 180 -> 240)
        ca, cb = A.get(c, ({}, {}, {}))[2], B.get(c, ({}, {}, {}))[2]; raw = lambda S: "\n".join(s[st:] for s, _, st in S.values()); ra, rb = raw(sa), raw(sb)
        for n in sorted((set(ca) & set(cb)) - set(names)):
            u, v = ca[n][0], cb[n][0]
            if u == v or not re.fullmatch(NUM, u) or not re.fullmatch(NUM, v): continue
            has = lambda text, x: any(val(m[0]) == val(x) for m in re.finditer(NUM, text))
            if re.search(r"\b" + n + r"\b", rb) or (has(ra, u) and has(rb, v) and not has(ra, v)):
                s = open(os.path.join(new, cb[n][1]), errors="replace").read(); out.append(("changed", c, f"{cb[n][1]}:{line(s, cb[n][2])}", f"{n} = {u} -> {v}, which a test names or repeats", not excused(s, cb[n][2]) and not said(n)))
    return out


def report(new, old, show=print):
    r = compare(old, new); bad = [x for x in r if x[4]]
    for what, c, where, text, need in sorted(r, key=lambda x: (not x[4], x[1], x[2])): show(f"{what:<8}{c:<14}{where + '  ' if where else ''}{text}" + ("   <- no reason beside it (// limit: ..., QA yes)" if need else ""))
    show(f"tests against the last promoted copy: {len(r)} changes, {len(bad)} without a reason"); return bad


if __name__ == "__main__":
    if set(sys.argv[1:]) & {"-h", "--help"}: print(__doc__); sys.exit(0)
    a = sys.argv[1:]; new = a[0] if a else os.path.dirname(os.path.dirname(os.path.abspath(__file__))); old = a[1] if len(a) > 1 else os.path.expanduser("~/Library/Caches/Palisade-dev/good")
    if not (os.path.isdir(new + "/crates") and os.path.isdir(old + "/crates")): print("test_limits: no source tree in", new, "or", old); sys.exit(2)
    sys.exit(1 if report(new.rstrip("/"), old.rstrip("/")) else 0)
