#!/usr/bin/env python3
"""Ask our own jobs to wait for one important run. Running jobs always finish, nothing is stopped, and a hold ends by itself.
  tools/hold.sh priority NAME --for 45 --why "promotion 3"     its programs go to the front of the GPU queue; new `cargo run` and Python jobs for the build box wait. Tests, checks and builds go on
  tools/hold.sh quiet NAME --for 25 --why "full match"         every new job of ours waits: GPU, build box, checks, builds
  tools/hold.sh end NAME                                       when it is done    |    tools/hold.sh     shows the hold
The job itself runs with PAL_HOLD=NAME in its environment. At most 45 minutes (priority) or 25 (quiet). One hold at a time. Put one up only with the Director's word.
Private copies made earlier carry older tools, which know only the front places in the GPU queue. Exit: 0 done, 2 refused."""
import argparse, os, re, sys, time
import pallib as P

LONG = {"priority": 45, "quiet": 25}


def main():
    if sys.argv[1:2] == ["wait"]: P.hold_wait(sys.argv[2], sys.argv[3:]); return
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); ap.add_argument("mode", nargs="?", choices=["priority", "quiet", "end"]); ap.add_argument("name", nargs="?"); ap.add_argument("--for", dest="mins", type=float); ap.add_argument("--why", default="")
    ap.add_argument("--lanes", default="", help="build box lanes of the job that cannot set PAL_HOLD, as a regular expression"); a = ap.parse_args(); h = P.hold()
    if not a.mode: P.info(P.hold_text(h) if h else "no hold"); return
    if not a.name or not re.fullmatch(r"[\w.-]+", a.name): P.fail("give the hold a name: letters, digits, _ . -"); sys.exit(2)
    if h and h["name"] != a.name: P.fail(f"another hold is up: {P.hold_text(h)}"); sys.exit(2)
    if a.mode == "end":
        if h: P.save_json(P.HOLD, {**h, "until": time.time()})
        P.ok("no hold"); return
    m = a.mins or LONG[a.mode]
    if not 0 < m <= LONG[a.mode]: P.fail(f"at most {LONG[a.mode]} minutes for {a.mode}"); sys.exit(2)
    re.compile(a.lanes); P.save_json(P.HOLD, dict(name=a.name, mode=a.mode, why=a.why, lanes=a.lanes, since=time.time(), until=time.time() + m * 60)); P.ok(P.hold_text(P.hold()))


if __name__ == "__main__": main()
