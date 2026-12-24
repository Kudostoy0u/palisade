#!/usr/bin/env python3
"""Checks that need no compiler: leftover stubs, determinism hazards, public-API drift, file ownership.
  static_checks.py [--crate X]            report; exit 1 on a failure
  static_checks.py --api-accept [--crate X]   accept the current public API as the contract (Director approval needed)
  static_checks.py --api-snapshot DIR     build the baseline from another tree (used once, from the original stubs)"""
import argparse, bisect, fnmatch, functools, hashlib, os, re, sys
import pallib as P, test_limits as T

API = P.rp("tools", "api_baseline.json")
SIM_CRATES = ("pal_move", "pal_build", "pal_sim", "pal_ai", "pal_world")


# ---------------------------------------------------------------- lexing
TOKEN = re.compile(r"""//|/\*|(?<!\w)b?r#*"|"|'(?:\\x[0-9a-fA-F]{2}|\\u\{[^}]*\}|\\.|[^\\'])'""")
TEXT = re.compile(r'[^"\\]*(?:\\.[^"\\]*)*', re.S); NOTE = re.compile(r"/\*|\*/"); BRACKET = re.compile(r"[{(\[})\]]"); BODY = re.compile(r"[{;]"); VISIBLE = re.compile(r"[^\n]+")


def blanks(t): return VISIBLE.sub(lambda m: " " * len(m[0]), t)


@functools.lru_cache(maxsize=None)
def strip(src):
    """Blank out comments, string and char literals, keeping length and newlines."""
    out, i, n = [], 0, len(src)
    while m := TOKEN.search(src, i):
        a, t = m.start(), m[0]; lo = hi = None
        if t == "//": j = src.find("\n", a); lo, hi = a, n if j < 0 else j
        elif t == "/*":
            d, j = 1, a + 2
            while d and (k := NOTE.search(src, j)): d += 1 if k[0] == "/*" else -1; j = k.end()
            lo, hi = a, n if d else j
        elif t == '"': lo, hi = a + 1, TEXT.match(src, a + 1).end()
        elif t[0] == "'": lo, hi = a + 1, m.end() - 1
        else: q = '"' + "#" * t.count("#"); j = src.find(q, m.end()); lo, hi = a, n if j < 0 else j + len(q)
        out += [src[i:lo], blanks(src[lo:hi])]; i = hi if t in ("//", "/*") or t[0] in "rb" else hi + 1
        if i > hi: out.append(src[hi:i])
    return "".join(out) + src[i:]


def match_close(s, i):
    d = 0
    for m in BRACKET.finditer(s, i):
        d += 1 if m[0] in "{([" else -1
        if d == 0: return m.start()
    return len(s) - 1


@functools.lru_cache(maxsize=None)
def drop_tests(s):
    """Blank #[cfg(test)] items and #[test] functions."""
    for m in list(re.finditer(r"#\[(cfg\(test\)|test)\]", s)):
        a = m.start()
        b = BODY.search(s, m.end())
        if not b: continue
        e = match_close(s, b.start()) if s[b.start()] == "{" else b.start()
        s = s[:a] + blanks(s[a:e + 1]) + s[e + 1:]
    return s


def split_top(s):
    parts, d, cur = [], 0, ""
    for k, c in enumerate(s):
        if c in "([{<": d += 1
        elif c in ")]}" or (c == ">" and s[k - 1:k] not in ("-", "=")): d -= 1
        if c == "," and d == 0: parts.append(cur); cur = ""
        else: cur += c
    return [p.strip() for p in parts + [cur] if p.strip()]


def header_end(s, i, stops):
    """First stop character outside () and [], so `[Vec3; 4]` in a signature does not end it."""
    d = 0
    for k in range(i, len(s)):
        if d == 0 and s[k] in stops: return k
        d += (s[k] in "([") - (s[k] in ")]")
    return -1


def norm(t):
    t = re.sub(r"\b(?:\w+::)+(?=\w)", "", t)              # paths -> last segment
    return re.sub(r"\s+", "", re.sub(r"\b(mut|dyn|impl|ref|const|unsafe|extern)\s+", r"\1~", t)).replace("~", " ")


# ---------------------------------------------------------------- public API
ITEM = re.compile(r"(?P<vis>pub(?:\s*\([^)]*\))?\s+)?(?:default\s+)?(?:(?:const|unsafe|async|extern\s*(?:\"[^\"]*\")?)\s+)*?"
                  r"(?P<kw>fn|struct|enum|trait|impl|mod|const|static|type|use|union|macro_rules!)\b")


def parse_api(s, ctx, out):
    i, n = 0, len(s)
    while i < n:
        if s[i].isspace() or s[i] in ";,}": i += 1; continue
        if s[i] == "#":
            j = s.find("[", i); i = match_close(s, j) + 1 if j >= 0 else n; continue
        m = ITEM.match(s, i)
        if not m:                                           # macro invocation or something unknown: skip its block/line
            j = re.compile(r"[{(;]").search(s, i)
            if not j: return
            i = match_close(s, j.start()) + 1 if s[j.start()] in "{(" else j.end(); continue
        kw, pub = m["kw"], (m["vis"] or "").strip() == "pub"
        if kw in ("const", "static", "use", "type"):
            d, j = 0, m.end()
            while j < n and not (s[j] == ";" and d == 0): d += s[j] in "([{"; d -= s[j] in ")]}"; j += 1
            if pub and kw in ("const", "static", "type"):
                name, _, rest = s[m.end():j].strip().partition(":" if kw != "type" else "=")
                ty, _, val = rest.partition("=") if kw != "type" else (rest, "", "")
                num = re.fullmatch(r"\s*[-\d._ /*+()a-z]+\s*", val)
                out.setdefault(f"{ctx}{name.strip()}", set()).add(f"{kw} {norm(ty)}" + (f"={norm(val)}" if num else ""))
            i = j + 1; continue
        k = header_end(s, m.end(), "{;(" if kw in ("struct", "enum", "union") else "{;")
        if k < 0: return
        if kw == "macro_rules!": i = match_close(s, k) + 1; continue
        hdr = s[m.end():k].strip()
        end = match_close(s, k) if s[k] in "{(" else k
        body = s[k + 1:end] if s[k] in "{(" else ""
        i = end + 1
        if kw == "fn" and pub or (kw == "fn" and ctx.endswith("!")):
            name = re.match(r"\w+", hdr); a = hdr.find("(")
            if name and a >= 0:
                b = match_close(hdr, a)
                gen = hdr[name.end():a]
                ps = [p if re.fullmatch(r"&?\s*('\w+\s+)?(mut\s+)?self", p) else p.split(":", 1)[-1] for p in split_top(hdr[a + 1:b])]
                out.setdefault(ctx.rstrip("!") + name[0], set()).add(f"fn{norm(gen)}({','.join(norm(p) for p in ps)}){norm(hdr[b + 1:])}")
        elif kw == "impl":
            hdr = re.sub(r"^<[^{]*?>\s+(?=\w)", "", hdr)
            if " for " not in hdr: parse_api(body, re.match(r"[\w:]+", hdr)[0].split("::")[-1] + "." if re.match(r"\w", hdr) else ctx, out)
        elif kw == "mod":
            parse_api(body, ctx, out)
        elif pub and kw in ("struct", "enum", "union"):
            name = re.match(r"\w+", hdr)
            if not name or "$" in body: continue
            out.setdefault(name[0], set()).add(kw)
            body = re.sub(r"#\[[^\]]*\]", "", body)
            for f in split_top(body):
                if kw == "enum": out[name[0]].add("variant " + norm(f))
                elif f.startswith("pub ") and ":" in f:
                    fn, ty = f[4:].split(":", 1); out[name[0]].add(f"field {fn.strip()}:{norm(ty)}")


def crate_api(d): return T.remember("api", d, __file__, lambda: api_now(d))


def api_now(d):
    out = {}
    for f in P.source_files(os.path.join(d, "src")):
        if f.endswith(".rs"):
            with open(f, errors="replace") as fh: parse_api(drop_tests(strip(fh.read())), "", out)
    return {k: sorted(v) for k, v in sorted(out.items())}


def api_drift(base, cur):
    """[(key, what)] contract entries that disappeared or changed. Additions are fine."""
    bad = []
    for k, sigs in base.items():
        have = cur.get(k)
        if have is None: bad.append((k, "REMOVED")); continue
        for s in sigs:
            if s not in have:
                near = [h for h in have if h.split(":")[0].split("(")[0] == s.split(":")[0].split("(")[0]]
                bad.append((k, f"{s}  ->  {near[0] if near else 'gone'}"))
    return bad


# ---------------------------------------------------------------- source greps
RULES = [  # (severity, name, regex, crates or None)
    ("FAIL", "stub left behind", r"\b(todo|unimplemented)!\s*\(", None),
    ("FAIL", "debug print", r"\bdbg!\s*\(", None),
    ("FAIL", "wall clock in deterministic code", r"\b(Instant|SystemTime)::now\b", ("pal_move", "pal_build", "pal_sim", "pal_ai")),
    ("FAIL", "unseeded randomness", r"\b(thread_rng|from_entropy|getrandom|RandomState)\b", SIM_CRATES),
    ("warn", "HashMap iteration order (differs per process) can leak into the sim: sort by id",
     r"\b(pieces|build\s*\.\s*slots)\s*\.\s*(iter|iter_mut|values|values_mut|keys|drain|retain)\s*\(", ("pal_build", "pal_sim", "pal_ai")),
    ("warn", "HashMap iteration order (differs per process) can leak into the sim: sort by id", r"\bself\s*\.\s*slots\s*\.\s*(iter|values|keys|drain|retain)\w*\s*\(", ("pal_build",)),
    ("warn", "thread sleep / spin", r"\bthread::sleep\b", SIM_CRATES + ("pal_render", "pal_fx", "pal_ui")),
]


def scan_sources(name, d): return T.remember("scan " + name, d, __file__, lambda: scan_now(name, d))


def scan_now(name, d):
    res, calls = [], {"unwrap/expect": 0, "panic!": 0, "unsafe": 0}
    for f in P.source_files(os.path.join(d, "src")):
        if not f.endswith(".rs"): continue
        with open(f, errors="replace") as fh: s = drop_tests(strip(fh.read()))
        nl = [i for i, c in enumerate(s) if c == "\n"]
        for sev, what, rx, only in RULES:
            if only and name not in only: continue
            for m in re.finditer(rx, s):
                res.append((sev, what, f"{P.rel(f)}:{bisect.bisect_left(nl, m.start()) + 1}"))
        calls["unwrap/expect"] += len(re.findall(r"\.(?:unwrap|expect)\s*\(", s))
        calls["panic!"] += len(re.findall(r"\bpanic!\s*\(", s)); calls["unsafe"] += len(re.findall(r"\bunsafe\b", s))
    return res, calls


EMPTY_FN = re.compile(r"\bpub\s+fn\s+(\w+)[^;{]*[(,]\s*_\w+\s*:[^{]*\{\s*\}")    # `pub fn register(_reg: ..) {}`


def stubs(d):
    """(todo!/unimplemented! count, [no-op public functions with ignored parameters])"""
    return T.remember("stubs", d, __file__, lambda: stubs_now(d))


def stubs_now(d):
    n, empty = 0, []
    for f in P.source_files(os.path.join(d, "src")):
        if f.endswith(".rs"):
            with open(f, errors="replace") as fh: s = drop_tests(strip(fh.read()))
            n += len(re.findall(RULES[0][2], s))
            empty += [f"{P.rel(f)}:{s.count(chr(10), 0, m.start()) + 1} {m[1]}" for m in EMPTY_FN.finditer(s)]
    return n, empty


# ---------------------------------------------------------------- ownership
def owners():
    rows = []
    with open(P.rp("tools", "ownership.txt")) as f:
        for l in f:
            if l.strip() and not l.startswith("#"): g, who = l.split(None, 1); rows.append((g, who.strip()))
    return rows


def owner_of(path, rows): return next((w for g, w in rows if fnmatch.fnmatch(path, g)), None)


def all_files():
    out = []
    for base, dirs, files in os.walk(P.ROOT):
        r = os.path.relpath(base, P.ROOT)
        dirs[:] = [d for d in dirs if not (d == "target" or d == "__pycache__" or d.startswith(".") or (r == "." and d == "shots"))]
        out += [os.path.normpath(os.path.join(r, f)) for f in files if f != ".DS_Store"]
    return out


def ownership_report(update=True):
    """Unowned/stray files, and what changed per department since the last report (no git here, so by content hash)."""
    rows, files, snap = owners(), all_files(), {}
    stray = [f for f in files if owner_of(f, rows) is None or re.search(r"\.(orig|rej|bak|tmp|swp)$|~$", f)
             or (f.lower().endswith((".png", ".jpg")) and not f.startswith(("qa/", "docs/")))]
    for f in files:
        try:
            with open(P.rp(f), "rb") as fh: snap[f] = hashlib.sha1(fh.read()).hexdigest()
        except OSError: pass
    path = os.path.join(P.STATE, "ownership.json"); old = P.load_json(path)
    changed = {}
    if old is not None:
        for f in sorted(set(old) | set(snap)):
            if old.get(f) != snap.get(f): changed.setdefault(owner_of(f, rows) or "UNOWNED", []).append(f)
    if update: P.save_json(path, snap)
    return stray, changed, old is None


# ---------------------------------------------------------------- report
PICTURES = dict(pal_props=1000, pal_app=1800, pal_render=300)      # MB per folder in shots/, others 500 (Director, 23 December: all together under 6 GB); pal_app holds the game's cache


def pictures(names):
    """[(crate, MB)] of folders in shots/ above their limit."""
    r = []
    for n in names:
        b = sum(os.lstat(os.path.join(d, f)).st_blocks * 512 for d, _, fs in os.walk(os.path.join(P.ROOT, "shots", n)) for f in fs if os.path.exists(os.path.join(d, f))) >> 20
        if b > PICTURES.get(n, 500): r.append((n, b))
    return r


def report(names, cr, ownership=True):
    base, failed = P.load_json(API, {}), 0
    P.head("static checks")
    for n in names:
        res, calls = scan_sources(n, cr[n]["dir"])
        groups = {}
        for sev, what, where in res: groups.setdefault((sev, what), []).append(where)
        for (sev, what), w in groups.items():
            (P.fail if sev == "FAIL" else P.warn)(f"{n}: {len(w)}x {what}: {', '.join(w[:3])}{' ...' if len(w) > 3 else ''}")
            failed += sev == "FAIL"
        empty = stubs(cr[n]["dir"])[1]
        if empty: P.warn(f"{n}: {len(empty)}x no-op stub: {', '.join(empty[:3])}{' ...' if len(empty) > 3 else ''}")
        if n in base:
            bad = api_drift(base[n], crate_api(cr[n]["dir"]))
            for k, what in bad[:12]: P.fail(f"{n}: contract drift: {k}: {what}")
            if len(bad) > 12: P.info(f"... {len(bad) - 12} more")
            failed += bool(bad)
            if not bad and not groups: P.ok(f"{n}: clean; API contract intact; " + ", ".join([f"{len(base[n])} items"] + [f"{v} {k}" for k, v in calls.items() if v]))
        elif not groups: P.ok(f"{n}: clean (no API baseline)")
    good = os.path.expanduser(os.environ.get("PAL_GREEN") or "~/Library/Caches/Palisade-dev") + "/good"
    if os.path.isdir(good + "/crates") and os.path.realpath(good) != os.path.realpath(P.ROOT):      # reported by name; whether it blocks, QA and Integration decide for promotion 5
        P.head("limits in tests against the last promoted copy")
        r = [x for x in T.compare(good, P.ROOT, set(names))]; bad = [x for x in r if x[4]]
        for what, c, where, text, _ in bad: P.warn(f"{c}: {what} {where} {text[:150]}: no reason beside it (// limit: why, QA yes)")
        P.ok(f"{len(r)} changes, {len(bad)} without a reason (all: python3 tools/test_limits.py)")
    for f in ("crates/pal_ui/tests/font_atlas.bin",):       # a system font's glyphs: made by a test, must not travel with the source
        if "pal_ui" in names and os.path.exists(os.path.join(P.ROOT, f)): P.fail(f"{f} must not lie in the source: it is made from a font of this Mac. Delete it; the test makes it again"); failed += 1
    for n, mb in pictures(names): P.warn(f"shots/{n} takes {mb:,} MB, the limit is {PICTURES.get(n, 500):,}: its owner clears old rounds (the last two stay, and promo3, promo4, golden images and what the owner of the game has seen)")
    if ownership:
        P.head("ownership")
        stray, changed, first = ownership_report()
        for f in stray[:15]: P.warn(f"stray or unowned file: {f}")
        if first: P.info("first run: snapshot stored, changes will be listed next time")
        for who, fs in sorted(changed.items()):
            (P.warn if who.startswith(("CONTRACT", "UNOWNED")) else P.info)(f"changed since last run, {who}: {', '.join(fs[:4])}{f' +{len(fs) - 4}' if len(fs) > 4 else ''}")
        if not stray and not changed and not first: P.ok("nothing changed, nothing stray")
    return failed


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--crate", action="append"); ap.add_argument("--api-accept", action="store_true"); ap.add_argument("--api-snapshot")
    a = ap.parse_args(); P.hold_wait("local"); cr = P.crates()
    names = a.crate or sorted(cr)
    if bad := [n for n in names if n not in cr]: sys.exit(f"unknown crate {bad}; have {' '.join(cr)}")
    if a.api_snapshot:
        d = os.path.join(a.api_snapshot, "crates")
        P.save_json(API, {n: crate_api(os.path.join(d, n)) for n in sorted(os.listdir(d)) if n not in ("pal_app", "pal_qa")}); return print("wrote", P.rel(API))
    if a.api_accept:
        b = P.load_json(API, {})
        for n in names:
            if n not in ("pal_app", "pal_qa"): b[n] = crate_api(cr[n]["dir"])
        P.save_json(API, b); return print("accepted current API for", " ".join(names))
    sys.exit(1 if report(names, cr) else 0)


if __name__ == "__main__": main()
