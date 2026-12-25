#!/usr/bin/env python3
"""Loopback rendezvous for the public PALISADE lobby. Terminate HTTPS upstream.

Start beside pal_server --public using the same private --run directory and
--build "$(./pal_server --build)". The server's identity key stays in memory.
Only the public certificate and ephemeral client invitation are sent out.
"""
import argparse
import ipaddress
import json
import os
from pathlib import Path
import re
from http.server import BaseHTTPRequestHandler, HTTPServer
import time


def lookup(folder, address, port, build, body):
    """Use the server's atomic status files, refusing to advertise stale rooms."""
    try:
        request = json.loads(body)
    except (ValueError, UnicodeError, RecursionError):
        return 400, {}
    if not isinstance(request, dict) or not isinstance(request.get("b"), str):
        return 400, {}
    if request["b"] != build:
        return 200, {"s": "other"}
    try:
        state = json.loads((folder / "state").read_text())
        if abs(time.time() - int(state["t"])) <= 12:
            door = json.loads((folder / "door").read_text())
            cert, invitation = door["cert"], door["ckey"]
            if all(re.fullmatch("[a-f0-9]{64,400}", key) for key in (cert, invitation)):
                return 200, {"s": "ready", "a": address, "p": port,
                             "c": cert, "k": invitation}
    except (OSError, KeyError, TypeError, ValueError):
        pass
    return 200, {"s": "pending"}


class Handler(BaseHTTPRequestHandler):
    timeout = 3

    def do_POST(self):
        if self.path != "/":
            self.send_error(404)
            return
        try:
            length = int(self.headers.get("Content-Length", "0"))
        except ValueError:
            length = 0
        if not 0 < length <= 512 or "Transfer-Encoding" in self.headers:
            self.send_error(400)
            return
        cfg = self.server.cfg
        status, obj = lookup(cfg.run, cfg.address, cfg.port, cfg.build, self.rfile.read(length))
        data = json.dumps(obj, separators=(",", ":")).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        # TLS proxy owns request logs. Don't record invitations or request bodies.
        pass


class Door(HTTPServer):
    next_renewal = 0

    def service_actions(self):
        # Independent of player requests. Renewal stops when this process exits.
        if time.monotonic() >= self.next_renewal:
            folder = self.cfg.run
            tmp = folder / ".renew"
            tmp.write_text(str(int(time.time()) + 300))
            tmp.replace(folder / "till")
            self.next_renewal = time.monotonic() + 60


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run", type=Path, required=True)
    parser.add_argument("--build", required=True)
    parser.add_argument("--address", required=True)
    parser.add_argument("--port", type=int, default=7177)
    parser.add_argument("--listen", type=int, default=8181)
    cfg = parser.parse_args()
    cfg.address = str(ipaddress.IPv4Address(cfg.address))
    if not re.fullmatch("[a-f0-9]{16}", cfg.build) or not 1024 <= cfg.port <= 65535:
        parser.error("Expected pal_server --build and a nonprivileged game port")
    os.umask(0o077)
    cfg.run.mkdir(exist_ok=True)
    with Door(("127.0.0.1", cfg.listen), Handler) as server:
        server.cfg = cfg
        server.service_actions()
        server.serve_forever()


if __name__ == "__main__":
    main()
