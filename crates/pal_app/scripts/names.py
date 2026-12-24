#!/usr/bin/env python3
"""names.py <log of a bake> <its exit code>: fails when the island asked for meshes nobody made. Allowed ones: names_allowed.txt beside this file."""
import os, re, sys
log = open(sys.argv[1], errors="replace").read(); rc = int(sys.argv[2])
allowed = {l.split()[0] for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "names_allowed.txt")) if l.strip() and not l.startswith("#")}
names, more = set(), 0
for n, listed in re.findall(r"pal_world: (\d+) mesh names missing[^\n]*e\.g\. (\[[^\n]*\])", log):
    got = re.findall(r'"([^"]+)"', listed); names |= set(got); more = max(more, int(n) - len(got))
for l in re.findall(r"planted fields without a mesh: ([^\n\"]+)", log): names |= {x.strip() for x in l.split(",")}
names |= set(re.findall(r"missing mesh ([\w/.-]+)", log))  # items, outfits, chests, the glider, the Courier: Ids::new in assets.rs
bad = sorted(names - allowed)
if bad or more: print(f"MISSING NAMES: {', '.join(bad)}" + (f" and {more} more that pal_world does not list" if more else "")); sys.exit(1)
if rc or '"baked":true' not in log: print(f"MISSING NAMES: the island was not generated (exit code {rc})"); sys.exit(1)
print("names: every mesh the island asks for exists")
