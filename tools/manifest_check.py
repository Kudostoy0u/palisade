#!/usr/bin/env python3
"""Cargo manifests that name files which do not exist, or that cargo cannot load.
Measured with cargo 1.97: an [[example]] without `path` whose file is missing, broken TOML, or a crate folder without Cargo.toml stops cargo for EVERY crate.
With an explicit `path` it stops only that crate's own tests and --workspace runs.
  python3 tools/manifest_check.py [--crate pal_x]     exit 1 if a named crate (default: any) is broken
Runs in tools/check.sh and, on the exact files being shipped, in tools/remote.sh."""
import argparse, os, sys, tomllib
import pallib as P, static_checks as S

KINDS = dict(example="examples", bin="src/bin", test="tests", bench="benches")


def check(d, root):
    """[(stops everybody, message)] for the crate directory `d`; `root` is the parsed workspace manifest."""
    f = os.path.join(d, "Cargo.toml"); out = []; has = lambda p: os.path.isfile(os.path.join(d, p))
    try:
        with open(f, "rb") as fh: m = tomllib.load(fh)
    except OSError: return [(True, "the folder has no Cargo.toml")]
    except (tomllib.TOMLDecodeError, UnicodeDecodeError) as e: return [(True, f"Cargo.toml does not parse: {e}")]
    pkg = m.get("package", {}); name = pkg.get("name")
    if not name: return [(True, "Cargo.toml has no [package] name")]
    lib = m.get("lib", {}).get("path")
    bad = lambda s, everybody=True: out.append((everybody, s))
    if lib and not has(lib): bad(f"[lib] names {lib}, which does not exist")
    if not lib and not has("src/lib.rs") and not has("src/main.rs") and not m.get("bin"): bad("has neither src/lib.rs nor src/main.rs")
    if isinstance(pkg.get("build"), str) and not has(pkg["build"]): bad(f"build script {pkg['build']} does not exist")
    for kind, folder in KINDS.items():
        seen = set()
        for t in m.get(kind, []):
            n = t.get("name")
            if not n: bad(f"a [[{kind}]] entry has no name"); continue
            if n in seen: bad(f"[[{kind}]] \"{n}\" is listed twice")
            seen.add(n); opts = [t["path"]] if "path" in t else [f"{folder}/{n}.rs", f"{folder}/{n}/main.rs"] + ["src/main.rs"] * (kind == "bin" and n == name)
            if not any(map(has, opts)): bad(f"[[{kind}]] \"{n}\" needs {opts[0]}, which does not exist: create the file first, then the entry", "path" not in t)
    shared = root.get("workspace", {}).get("dependencies", {}); base = os.path.dirname(os.path.dirname(d)); tables = [m, *m.get("target", {}).values()]
    for tab in tables:
        for sec in ("dependencies", "dev-dependencies", "build-dependencies"):
            for dep, v in tab.get(sec, {}).items():
                v = v if isinstance(v, dict) else {}; home = d
                if v.get("workspace"):
                    if dep not in shared: bad(f"{dep}.workspace = true, but the root Cargo.toml has no such dependency"); continue
                    v = shared[dep] if isinstance(shared[dep], dict) else {}; home = base
                if "path" in v and not os.path.isfile(os.path.join(home, v["path"], "Cargo.toml")): bad(f"depends on {dep} at {v['path']}, which has no Cargo.toml")
    return list(dict.fromkeys(out))


def check_all(root=P.ROOT):
    """{crate folder name: [(stops everybody, message)]} for broken crates only. Raises ValueError if the workspace manifest itself is broken."""
    try:
        with open(os.path.join(root, "Cargo.toml"), "rb") as f: r = tomllib.load(f)
    except (OSError, tomllib.TOMLDecodeError) as e: raise ValueError(f"the root Cargo.toml is broken (Director): {e}") from None
    c = os.path.join(root, "crates"); res = {n: check(os.path.join(c, n), r) for n in sorted(os.listdir(c)) if os.path.isdir(os.path.join(c, n))}
    return {n: w for n, w in res.items() if w}


def owner(n):
    rows = S.owners(); return S.owner_of(f"crates/{n}/Cargo.toml", rows) or "no owner on file"


def report(names, root=P.ROOT):
    """Print; returns the number of broken crates among `names` (others only warn). names=None: all count."""
    try: bad = check_all(root)
    except ValueError as e: P.fail(str(e)); return 1
    n = 0
    for c, why in bad.items():
        mine = names is None or c in names; n += mine
        for everybody, w in why: (P.fail if mine else P.warn)(f"crates/{c}/Cargo.toml ({owner(c)}): {w}" + (" [stops cargo for everybody]" if everybody else ""))
    if not bad: P.ok("every manifest entry has its file")
    return n


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("--crate", action="append"); a = ap.parse_args(); sys.exit(1 if report(a.crate) else 0)


if __name__ == "__main__": main()
