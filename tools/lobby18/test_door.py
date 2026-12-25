"""Protocol smoke test on a temporary loopback lobby. No credentials required."""
import json
import tempfile
import time
import unittest
import urllib.request
from argparse import Namespace
from pathlib import Path
from threading import Thread

from door import Door, Handler


class Discovery(unittest.TestCase):
    def test_door(self):
        with tempfile.TemporaryDirectory() as d, Door(("127.0.0.1", 0), Handler) as server:
            folder = Path(d)
            cfg = Namespace(run=folder, address="192.0.2.1", port=7177, build="0000000000000001")
            server.cfg = cfg
            server.service_actions()
            self.assertTrue(int((folder / "till").read_text()) > time.time() + 90)
            thread = Thread(target=server.serve_forever, daemon=True)
            thread.start()

            def request(body):
                encoded = json.dumps(body).encode()
                url = "http://127.0.0.1:%d/" % server.server_port
                with urllib.request.urlopen(url, data=encoded, timeout=3) as res:
                    self.assertEqual(res.headers.get("Cache-Control"), "no-store")
                    data = res.read()
                    self.assertNotIn(b" ", data)  # client's compact JSON reader
                    return json.loads(data)

            try:
                self.assertEqual(request({"b": "old"}), {"s": "other"})
                body = {"b": cfg.build}
                self.assertEqual(request(body), {"s": "pending"})
                (folder / "door").write_text(json.dumps({"cert": "f"*88, "ckey": "a"*166}))
                (folder / "state").write_text(json.dumps({"t": int(time.time())}))
                self.assertEqual(request(body), {"s": "ready", "a": cfg.address, "p": 7177,
                                                 "c": "f"*88, "k": "a"*166})
                (folder / "state").write_text(json.dumps({"t": int(time.time()) - 30}))
                self.assertEqual(request(body), {"s": "pending"})
            finally:
                server.shutdown()
                thread.join()


if __name__ == "__main__":
    unittest.main()
