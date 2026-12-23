#!/usr/bin/env python3
"""Which leads have messages they have not read yet, and for how long.
  python3 tools/inbox.py [--minutes 5] [--all]     --all also lists the subagents of leads
A message reaches an agent only at its next tool call, so a lead inside one long blocking call cannot hear anybody. Source: the transcripts Claude Code
keeps on this Mac for this session. Only ids, times and a hash of each message are kept (target/tools/inbox.json), never text. Reads just what is new."""
import argparse, calendar, glob, json, os, re, sys, time, zlib
import pallib as P

STORE = os.path.join(P.STATE, "inbox.json"); LATE = 5; KEY = 60; FORGET = 6 * 3600


def session():
    """Folder of the newest session of this workspace, or None."""
    base = os.path.expanduser(os.environ.get("PAL_TRANSCRIPTS") or "~/.claude/projects/" + re.sub(r"[^A-Za-z0-9]", "-", P.ROOT)); c = [f[:-6] for f in glob.glob(base + "/*.jsonl") if os.path.isdir(f[:-6] + "/subagents")]
    return max(c, key=lambda d: os.path.getmtime(d + ".jsonl")) if c else None


def secs(t): return calendar.timegm(time.strptime(t[:19], "%Y-%m-%dT%H:%M:%S"))
def flat(s): return re.sub(r"\s+", " ", s).strip()
def digest(s): return f"{zlib.crc32(s.encode()):08x}"


def texts(v):
    if isinstance(v, str): yield v
    elif isinstance(v, dict): yield from texts(v.get("text") or v.get("content") or v.get("prompt") or "")
    elif isinstance(v, list):
        for x in v: yield from texts(x)


def records(path, start):
    """(records that may matter, end offset). Stops before a half-written last line."""
    out = []
    with open(path, "rb") as f:
        f.seek(start); end = start
        for l in f:
            if not l.endswith(b"\n"): break
            end += len(l)
            if b'"SendMessage"' in l or b'"queued_command"' in l or b"sent a message" in l or b"<agent-message" in l:
                try: out.append(json.loads(l))
                except ValueError: pass
    return out, end


def arrived(rec):
    """[(time, text)] of everything that was put in front of the agent."""
    out = []
    for r in rec:
        a = r.get("attachment") or {}
        if "timestamp" in r and (r.get("type") == "user" or a.get("type") == "queued_command"): out.append((secs(r["timestamp"]), flat(" ".join(texts(a.get("prompt") if a else (r.get("message") or {}).get("content"))))))
    return out


def update(d, st):
    """Advance `st` = {files: {id: [[time, offset] of the last runs]}, open: [[to, sent, hash, length]]}."""
    files = {os.path.basename(f)[6:-6]: f for f in glob.glob(d + "/subagents/agent-*.jsonl")}; files["main"] = d + ".jsonl"; pos = st.setdefault("files", {}); got, fresh, start = {}, {}, time.time()
    st["open"] = [m for m in st.get("open", []) if time.time() - m[1] < FORGET]
    for i, f in files.items():
        h = pos.get(i) or [[0, 0]]; h = [[0, 0]] if os.path.getsize(f) < h[-1][1] else h; got[i], end = records(f, h[-1][1]); pos[i] = [h[0]] + h[1:][-60:] + [[start, end]]
        for r in got[i]:
            for b in ((r.get("message") or {}).get("content") or []) if r.get("type") == "assistant" else []:
                if not (isinstance(b, dict) and b.get("type") == "tool_use" and b.get("name") == "SendMessage" and isinstance(b.get("input"), dict)): continue
                k = flat(str(b["input"].get("message") or ""))[:KEY]; to = str(b["input"].get("to") or "").split(" ")[0]; at = secs(r["timestamp"])
                if k and to in files and to != "main" and time.time() - at < FORGET: st["open"].append([to, at, digest(k), len(k)]); fresh[to] = min(at, fresh.get(to, at))
    left = []
    for i in {m[0] for m in st["open"]}:
        # A new message may have arrived in a stretch read before its sending was seen: go back to the last run before it was sent.
        seen = arrived(records(files[i], max([o for t, o in pos[i] if t < fresh[i] - 30] or [0]))[0] if i in fresh else got[i]) if i in files else []; memo = {}
        def has(m):
            for n, (at, t) in enumerate(seen):
                if at + 2 < m[1]: continue
                if (n, m[3]) not in memo: memo[n, m[3]] = {digest(t[j:j + m[3]]) for j in range(max(1, len(t) - m[3] + 1))} if len(t) < 40000 else {digest(t[j:j + m[3]]) for j in range(4000)}
                if m[2] in memo[n, m[3]]: return True
            return False
        left += [m for m in st["open"] if m[0] == i and not has(m)]
    st["open"] = sorted(left, key=lambda m: m[1]); return st


def waiting(path):
    """(tool, minutes) of the oldest call that has not returned, or None. Looks at the end of the transcript only."""
    size = os.path.getsize(path); calls = {}
    with open(path, "rb") as f:
        f.seek(max(0, size - 4_000_000)); raw = f.read().split(b"\n")[1 if size > 4_000_000 else 0:]
    for l in raw:
        if b'"tool_use"' not in l and b'"tool_result"' not in l: continue
        try: r = json.loads(l)
        except ValueError: continue
        if r.get("type") not in ("assistant", "user"): continue
        for b in (r.get("message") or {}).get("content") or []:
            if not isinstance(b, dict): continue
            if b.get("type") == "tool_use" and r["type"] == "assistant": calls[b.get("id")] = (b.get("name"), secs(r["timestamp"]))
            elif b.get("type") == "tool_result": calls.pop(b.get("tool_use_id"), None)
    if not calls: return None
    n, t = min(calls.values(), key=lambda x: x[1]); return n, (time.time() - t) / 60


def line(n, i, age, k, quiet):
    d = session(); w = waiting(f"{d}/subagents/agent-{i}.jsonl") if d else None
    return f"{n} ({i}): {k} unread, oldest {age:.0f} min; " + (f"inside one {w[0]} call for {w[1]:.0f} min" if w else f"last sign of life {quiet:.0f} min ago")


def unread(minutes=LATE, everybody=False, now=None):
    """[(name, id, minutes the oldest message waits, how many wait, minutes since the agent last wrote anything)], or None without a transcript."""
    d = session()
    if not d: return None
    st = P.load_json(STORE, {}) or {}
    if st.get("session") != os.path.basename(d): st = dict(session=os.path.basename(d))
    update(d, st); P.save_json(STORE, st); now = now or time.time(); out = []
    for i in {m[0] for m in st["open"]}:
        meta = P.load_json(f"{d}/subagents/agent-{i}.meta.json", {}) or {}; old = [m for m in st["open"] if m[0] == i]; age = (now - old[0][1]) / 60
        if age > minutes and (everybody or meta.get("spawnDepth") == 1): out.append((meta.get("description") or "?", i, age, len(old), (now - os.path.getmtime(f"{d}/subagents/agent-{i}.jsonl")) / 60))
    return sorted(out, key=lambda x: -x[2])


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("--minutes", type=float, default=LATE); ap.add_argument("--all", action="store_true"); a = ap.parse_args(); r = unread(a.minutes, a.all)
    if r is None: P.fail("no transcript of this session found"); sys.exit(2)
    for x in r: P.warn(line(*x))
    if not r: P.ok(f"no lead has had an unread message for more than {a.minutes:g} minutes")


if __name__ == "__main__": main()
