#!/usr/bin/env python3
"""Capture stamps: which source a picture was really made from.
  python3 tools/stamp.py a.png [b.png ...] [--visible pal_gear,pal_character]   show stamps; exit 1 if one is missing or stale
  python3 tools/stamp.py --hash [pal_gear ...]                                  source hashes of the live tree
pal_app writes a PNG text chunk "palisade-stamp" = {"v":1,"built":secs,"captured":secs,"scenario":..,"seed":..,"crates":{name: hash}}, with the hashes of
the tree the binary was built from. hash = FNV-1a 64 over src/** and build.rs, sorted by relative path: path, 0, content, 0."""
import argparse, json, os, struct, sys, time, zlib
import pallib as P

KEY = b"palisade-stamp"
# Crates that decide what things look like. pal_app is left out on purpose: it changes for many reasons that do not alter the art.
VISIBLE = ("pal_gear", "pal_character", "pal_cloth", "pal_bake", "pal_props", "pal_world", "pal_textures", "pal_build", "pal_vehicle", "pal_sandbox", "pal_render", "pal_fx", "pal_ui")
_PNG = b"\x89PNG\r\n\x1a\n"


def fnv(data, h=0xcbf29ce484222325):
    for b in data: h = ((h ^ b) * 0x100000001b3) & 0xffffffffffffffff
    return h


def crate_files(d):
    """[(relative path, absolute path)] that take part in the hash, bytewise sorted."""
    out = [("build.rs", os.path.join(d, "build.rs"))] if os.path.isfile(os.path.join(d, "build.rs")) else []
    for base, dirs, files in os.walk(os.path.join(d, "src")):
        dirs[:] = [x for x in dirs if not x.startswith(".")]
        out += [(os.path.relpath(os.path.join(base, f), d).replace(os.sep, "/"), os.path.join(base, f)) for f in files if not f.startswith(".")]
    return sorted(out, key=lambda x: x[0].encode())


def crate_hash(d, _cache={}):
    """Hash of one crate directory. Remembered by path, size and mtime, because FNV in Python takes about 0.1 s per MB."""
    files = crate_files(d); key = [(r, (s := os.stat(a)).st_size, s.st_mtime_ns) for r, a in files]; path = os.path.join(P.STATE, "hashes.json")
    if not _cache: _cache.update(P.load_json(path, {}) or {"": 0})
    sig = zlib.crc32(repr(key).encode()); sig = f"{sig}-{len(key)}-{sum(k[1] for k in key)}"; old = _cache.get(d)
    if old and old[0] == sig: return old[1]
    h = 0xcbf29ce484222325
    for r, a in files:
        with open(a, "rb") as f: h = fnv(r.encode() + b"\0" + f.read() + b"\0", h)
    _cache[d] = [sig, f"{h:016x}"]; P.save_json(path, _cache); return _cache[d][1]


def live(names=None): return {n: crate_hash(c["dir"]) for n, c in P.crates().items() if names is None or n in names}


def visible():
    """The visible crates that pal_app really links."""
    cr = P.crates(); seen, stack = set(), ["pal_app"]
    while stack:
        n = stack.pop()
        if n in seen or n not in cr: continue
        seen.add(n); stack += cr[n]["deps"]
    return [n for n in VISIBLE if n in seen]


def read(png):
    """The stamp dict, or None. Raises OSError when the file cannot be read."""
    with open(png, "rb") as f:
        if f.read(8) != _PNG: return None
        while len(h := f.read(8)) == 8:
            n, kind = struct.unpack(">I4s", h)
            if kind == b"IEND": return None
            if kind != b"tEXt" or n > 1 << 20: f.seek(n + 4, 1); continue
            k, _, v = f.read(n).partition(b"\0"); f.seek(4, 1)
            if k == KEY:
                try: d = json.loads(v)
                except ValueError: return None
                return d if isinstance(d, dict) and isinstance(d.get("crates"), dict) else None
    return None


def write(png, stamp):
    """Add or replace the stamp of a PNG (tests and tools that post-process captures; the app writes its own)."""
    with open(png, "rb") as f: b = f.read()
    body = KEY + b"\0" + json.dumps(stamp, separators=(",", ":")).encode("ascii"); chunk = struct.pack(">I", len(body)) + b"tEXt" + body + struct.pack(">I", zlib.crc32(b"tEXt" + body))
    out, i = b[:8], 8
    while i < len(b):
        n, kind = struct.unpack(">I4s", b[i:i + 8]); c = b[i:i + 12 + n]; i += 12 + n
        if not (kind == b"tEXt" and c[8:].startswith(KEY + b"\0")): out += c
        if kind == b"IHDR": out += chunk
    with open(png, "wb") as f: f.write(out)


def problems(png, vis=None, now=None):
    """Why this capture may not be shown as current: [] when it is."""
    try: s = read(png)
    except OSError as e: return [f"cannot be read: {e.strerror}"]
    if s is None: return ["no stamp: not captured by the game, or by a build older than the stamps"]
    now = now or live(); out = []; cr = P.crates()
    for n in vis or visible():
        if n not in s["crates"]: out.append(f"{n} is not in the stamp")
        elif n in now and s["crates"][n] != now[n]:
            t = max((os.path.getmtime(a) for _, a in crate_files(cr[n]["dir"])), default=0) - s.get("built", 0)
            out.append(f"{n} changed" + (f" (latest edit {t / 60:.0f} min after this build)" if t > 0 else " (built from other source)"))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("args", nargs="*"); ap.add_argument("--visible"); ap.add_argument("--hash", action="store_true"); a = ap.parse_args()
    if a.hash: print(json.dumps(live(a.args or None), indent=1)); return
    bad = 0; vis = a.visible.split(",") if a.visible else None
    for p in a.args:
        why = problems(p, vis); bad += bool(why); s = None if why and "read" in why[0] else read(p)
        (P.fail if why else P.ok)(f"{p}" + (f": built {time.strftime('%d %b %H:%M', time.localtime(s.get('built', 0)))}, scenario {s.get('scenario', '?')}" if s else "")); [P.info(w) for w in why]
    sys.exit(1 if bad else 0)


if __name__ == "__main__": main()
