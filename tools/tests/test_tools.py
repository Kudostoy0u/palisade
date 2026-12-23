#!/usr/bin/env python3
"""Self-test of the tools: python3 tools/tests/test_tools.py   (about 40 s, touches nothing outside a temp folder)"""
import contextlib, datetime, io, json, os, pathlib, shlex, shutil, subprocess, sys, tempfile, unittest
HERE = os.path.dirname(os.path.abspath(__file__)); TOOLS = os.path.dirname(HERE); sys.path.insert(0, TOOLS); sys.dont_write_bytecode = True
import pallib as P, perf_compare as C, static_checks as S


class Base(unittest.TestCase):
    def setUp(self): self.t = tempfile.TemporaryDirectory(); self.out = self.t.name
    def tearDown(self): self.t.cleanup()
    def tool(self, name, *args, fake="ok"):
        env = {**os.environ, "PAL_TOOLS_OUT": self.out, "TMPDIR": self.out, "PAL_APP": shlex.join([sys.executable, HERE + "/fake_app.py"]), "FAKE": fake, "PYTHONDONTWRITEBYTECODE": "1"}
        r = subprocess.run([sys.executable, os.path.join(TOOLS, name), *args], capture_output=True, text=True, env=env, timeout=120); return r.returncode, r.stdout + r.stderr


class Perf(Base):
    def test_canonical_names(self):
        self.assertEqual(C.canon({"frame_ms": {"p50": 1, "avg": 2}, "gpu_ms_p95": 3, "p99": 4, "cpu": 5, "ok": True, "label": "x"}), {"frame.p50": 1, "frame.mean": 2, "gpu.p95": 3, "frame.p99": 4, "cpu.mean": 5})
    def test_threshold_is_directional(self):
        v = lambda o, n, k="frame.p95": C.compare({k: o}, {k: n})[0][4]
        self.assertEqual([v(10, 10.7), v(10, 10.9), v(10, 9), v(1.0, 1.2), v(100, 80, "fps.mean"), v(100, 130, "fps.mean"), v(10, 99, "frame.max")], ["ok", "REGRESSED", "better", "noise", "REGRESSED", "better", "info"])
    def test_real_app_schema(self):
        st = lambda x: dict(p50=x, p95=x * 1.2, p99=x * 1.4, mean=x, max=x * 3)
        d = lambda **k: C.canon({**dict(frames=900, frame_ms=st(16.7), cpu_ms=st(4), gpu_ms=st(10.5), render_cpu_ms=st(1), render_scale=st(.67), phase=dict(sim_step=st(1), think=st(.8)), memory_mb=dict(max=900), dropped_frames=3), **k})
        bad = lambda n: [r[0] for r in C.compare(d(), n) if r[4] == "REGRESSED"]
        self.assertEqual(bad(d()), []); self.assertIn("render_scale.p50", bad(d(render_scale=st(.55)))); self.assertIn("phase.think.p50", bad(d(phase=dict(sim_step=st(1), think=st(1.2))))); self.assertEqual(bad(d(memory_mb=dict(max=1200))), ["memory.max"])
    def test_compare_cli_exit_codes(self):
        def w(n, d): p = os.path.join(self.out, n); P.save_json(p, d); return p
        a, b, junk = w("a.json", {"frame_ms": {"p50": 10}, "cpu_ms": 4}), w("b.json", {"frame_ms": {"p50": 12}, "cpu_ms": 4}), w("j.json", [1])
        self.assertEqual([self.tool("perf_compare.py", *x)[0] for x in ((a, a), (a, b), (b, a), (a, junk), (a, os.path.join(self.out, "none")))], [0, 1, 0, 2, 2])
        self.assertEqual(self.tool("perf_compare.py", a, w("c.json", {"frame_ms": {"p50": 10}}))[0], 1)      # a vanished metric is not a pass
    def test_bench(self):
        q = ("--runs", "2", "--seconds", "1", "--scenario", "ground")
        self.assertEqual(self.tool("bench.py", *q, "--save", "--force")[0], 0); self.assertEqual(self.tool("bench.py", *q)[0], 0)
        code, log = self.tool("bench.py", *q, fake="slow"); self.assertEqual(code, 1); self.assertIn("REGRESSED", log)
        self.assertEqual([self.tool("bench.py", *q, fake=f)[0] for f in ("crash", "nojson")], [1, 1])
        self.assertEqual(self.tool("bench.py", "--scenario", "nope")[0], 2)


class Shots(Base):
    def test_golden_cycle(self):
        q = ("--size", "640x416"); code, log = self.tool("shots.py", *q); self.assertEqual(code, 0, log); self.assertIn("no golden", log)
        self.assertEqual(self.tool("shots.py", "--accept")[0], 0); code, log = self.tool("shots.py", *q); self.assertEqual(code, 0, log); self.assertNotIn("no golden", log)
        code, log = self.tool("shots.py", *q, fake="changed"); self.assertEqual(code, 1); self.assertIn("changed [town]", log); self.assertTrue(os.path.exists(self.out + "/shots/regression/sheet.png"))
        self.assertEqual(self.tool("shots.py", *q, "--only", "forest", fake="crash")[0], 1); self.assertEqual(self.tool("shots.py", "--only", "nope")[0], 2)
    def test_noise_passes_but_a_missing_object_fails(self):
        import numpy as np; from PIL import Image; import image_diff as D
        r = np.random.default_rng(1); a = np.asarray(Image.linear_gradient("L").resize((960, 624)).convert("RGB"), np.int16)
        im = lambda x: Image.fromarray(np.clip(x, 0, 255).astype(np.uint8)); n = a + r.integers(-6, 7, a.shape); o = a.copy(); o[300:350, 400:450] = (200, 60, 40)
        f = lambda x: D.verdict(D.compare(im(a), im(x))[0], D.LIMITS)
        self.assertEqual(f(n), []); self.assertTrue(f(o)); self.assertTrue(f(a * 0.93))


class Soak(Base):
    def soak(self, fake, *x): return self.tool("soak.py", "--seeds", "1", "--minutes", "0.1", "--poll", "0.2", "--warmup", "1", *x, fake=fake)
    def test_faults(self):
        code, log = self.soak("ok"); self.assertEqual(code, 0, log)
        for fake, word, extra in (("panic", "panicked", ()), ("crash", "SIGBUS", ()), ("hang", "hang", ("--hang", "2")), ("leak", "memory grows", ()), ("spiky", "500 frame spikes", ())):
            with self.subTest(fake): code, log = self.soak(fake, *extra); self.assertEqual(code, 1, log); self.assertIn(word, log)


class Static(unittest.TestCase):
    def api(self, s): o = {}; S.parse_api(S.drop_tests(S.strip(s)), "", o); return {k: sorted(v) for k, v in o.items()}
    def test_api_ignores_cosmetics_and_sees_breaks(self):
        a = self.api("pub struct A { pub x: [f32; 3], y: u8 } impl A { pub fn go(&self, _p: &pal_core::Mesh) -> Vec<[u8; 2]> { todo!() } }")
        same = self.api("mod inner { pub struct A { /* } */ pub x: [f32;3], pub z: u8, y: u8 }\n impl A { pub fn go(&self, mesh: &Mesh) -> Vec<[u8;2]> { let s = \"}{\"; vec![] } fn hid(&self){} } }")
        self.assertEqual(S.api_drift(a, same), [])
        brk = self.api("pub struct A { pub x: [f32; 4] } impl A { pub fn go(&self, m: &Mesh, n: u8) -> Vec<[u8; 2]> { vec![] } }")
        self.assertEqual(len(S.api_drift(a, brk)), 2); self.assertEqual(S.api_drift(a, {})[0][1], "REMOVED")
    def test_strip(self):
        s = S.strip('let a = "todo!()"; // dbg!(\n let c = \'"\'; fn f<\'a>(x: &\'a str) { r#"dbg!("#; todo!() } #[cfg(test)] mod t { fn x() { dbg!(1) } }')
        self.assertEqual(s.count("dbg!("), 1); self.assertEqual(S.drop_tests(s).count("dbg!("), 0); self.assertEqual(s.count("todo!("), 1)
    def test_owners(self):
        o = S.owners(); self.assertEqual([S.owner_of(p, o) for p in ("crates/pal_props/src/kit/roof.rs", "tools/x.py", "junk.txt")], ["Architecture", "Tooling", None])
    def test_last_json(self): self.assertEqual(P.last_json('log\n{"a": 1}\n{\n "b": {"c": 2}\n}\n[x] {no'), {"b": {"c": 2}})


class Assets(unittest.TestCase):
    GOOD = dict(tris=[1000, 400, 100], facing=[1000, 400, 100], flipped=[0, 0, 0], degenerate=[0, 0, 0], nonfinite=[0], bad_index=[0], bad_mat=[0], bad_skin=[0], zero_normal=[0], bad_shapes=0, inside_out=0, lod_dist=[10, 30, 90], shape_excess=0.0, shapes=2, passable=True, skinned=False)
    def j(self, spec=None, **k): import asset_audit as A; f, w = A.judge({**self.GOOD, **k}, spec or {}); return len(f), len(w)
    def test_judge(self):
        self.assertEqual(self.j(dict(tris=(500, 3000), solid=True, walk=True)), (0, 0))
        for k in (dict(nonfinite=[1]), dict(tris=[1000, 1200, 100]), dict(lod_dist=[10, 10, 90]), dict(inside_out=600), dict(flipped=[900, 0, 0]), dict(tris=[0])): self.assertGreaterEqual(self.j(**k)[0], 1, k)
        self.assertEqual([self.j(s, **k)[0] for s, k in ((dict(solid=True), dict(shapes=0)), (dict(walk=True), dict(passable=False)), (dict(skin=True), {}), (dict(tris=(1, 400)), {}))], [1, 1, 1, 1])
        self.assertEqual(self.j(dict(tris=(1, 900))), (0, 1)); self.assertEqual(self.j(dict(tris=(3000, 9000))), (0, 1))
    def test_hero_minimum_fails(self):
        self.assertEqual(self.j(dict(tris=(3000, 9000), hero=True)), (1, 0)); self.assertEqual(self.j(dict(tris=(500, 3000), hero=True)), (0, 0))
    def test_copies_need_a_valid_alias(self):
        import asset_audit as A; d = datetime.date; man = {n: dict(hero=n != "clutter/c") for n in ("outfit/0", "outfit/1", "outfit/2", "clutter/c")}
        me = {n: dict(geo=g) for n, g in (("outfit/0", "a"), ("outfit/1", "a"), ("outfit/2", "b"))}; f = lambda alias, meshes=me: A.copies(meshes, man, alias, d(2026, 12, 23))
        r = f({}); self.assertEqual(list(r), ["outfit/1"]); self.assertIn("same geometry as outfit/0", r["outfit/1"][0][0])
        self.assertEqual([len(x) for x in f({"outfit/1": ("outfit/0", "Characters", d(2026, 12, 23))})["outfit/1"]], [0, 1])          # still valid on its last day
        self.assertIn("expired", f({"outfit/1": ("outfit/0", "Characters", d(2026, 12, 22))})["outfit/1"][0][0])
        self.assertEqual(len(f({"outfit/1": ("outfit/2", "Characters", d(2027, 1, 1))})["outfit/1"][0]), 1)                          # alias of the wrong mesh
        self.assertIn("remove its alias", f({"outfit/2": ("outfit/0", "Characters", d(2027, 1, 1))})["outfit/2"][1][0])
        self.assertEqual(f({}, {n: dict(geo="z") for n in ("outfit/0", "clutter/c")}).keys(), {"clutter/c"})                         # copy of a hero mesh
    def test_manifest_grammar(self):
        import asset_audit as A
        with tempfile.TemporaryDirectory() as t:
            def r(x):
                with open(t + "/m", "w") as f: f.write("outfit/ 0 1 | tris=1-2 hero\n" + x)
                return A.read_manifest(t + "/m")
            _, a, k = r("alias outfit/1 = outfit/0 owner=Art direction until=2026-12-30\nrule gate on\n"); self.assertEqual(a["outfit/1"], ("outfit/0", "Art direction", datetime.date(2026, 12, 30))); self.assertEqual(k, dict(textures=False, gate=True))
            for x in ("alias outfit/1 = outfit/0 owner=X\n", "alias outfit/1 = outfit/0 until=2026-12-30\n", "alias outfit/9 = outfit/0 owner=X until=2026-12-30\n", "rule gate maybe\n"):
                with self.subTest(x): self.assertRaises(ValueError, r, x)
    def test_switchable_rules(self):
        import asset_audit as A
        with tempfile.TemporaryDirectory() as t:
            open(t + "/r01_a.png", "w").close(); rec = dict(item="gear/ar", verdict="PASS", by="Art direction", captures="r01_*", geo="g")
            def h(*recs, m={}, **rules):
                with open(t + "/rec", "w") as f: f.writelines(json.dumps(r) + "\n" for r in recs)
                return len(A.judge_hero(dict(mesh="gear/ar", geo="g", **m), {**dict(textures=False, gate=False), **rules}, A.gate_records(t + "/rec", t)))
            self.assertEqual([h(), h(textures=True), h(m=dict(texset="ar"), textures=True)], [0, 1, 0]); self.assertEqual([h(gate=True), h(rec, gate=True), h(rec, {**rec, "verdict": "FAIL"}, gate=True)], [1, 0, 1])
            self.assertEqual([h({**rec, **x}, gate=True) for x in (dict(captures="r02_*"), dict(captures=""), dict(geo="old"), dict(by=""))], [1, 1, 1, 1])
    def test_unmeasured_is_never_zero_missing(self):
        import asset_audit as A; man = {"gear/ar": dict(hero=True), "outfit/0": {}, "outfit/1": {}}; old, P.STATE = P.STATE, tempfile.mkdtemp()
        try:
            def rep(want):
                o = io.StringIO()
                with contextlib.redirect_stdout(o): c = A.report([dict(group="character", seconds=1, meshes=1, mb=1, panic=None), dict(self.GOOD, mesh="outfit/0", group="character", verts=[1])], [], man, {}, dict(textures=False, gate=False), {}, want, False, 1)
                return c, o.getvalue(), P.load_json(P.STATE + "/assets.json")
            c, log, j = rep(["character", "gear"]); self.assertEqual(c, 1); self.assertIn("gear: NOT MEASURED, 1 required", log); self.assertIn("1 missing in the measured groups, NOT MEASURED: gear", log); self.assertIn("gear", j["not_measured"]); self.assertEqual(j["fail"], 2)
            self.assertEqual(rep(["character"])[2]["fail"], 1)                      # not asked for: said, but not a failure
        finally: shutil.rmtree(P.STATE); P.STATE = old
    def test_manifest_matches_design(self): import asset_audit as A; m = A.manifest(); self.assertGreater(len(m), 300); self.assertEqual(A.design_drift(m), [])


class Tree(unittest.TestCase):
    """A small fake workspace with a verified copy beside it."""
    def setUp(self):
        self.t = os.path.realpath(tempfile.mkdtemp()); self.live, self.green = self.t + "/live", self.t + "/green"; self.state, P.STATE = P.STATE, self.t + "/state"
        for root in (self.live, self.green + "/good"):
            self.w(root + "/Cargo.toml", '[workspace]\nmembers=["crates/*"]\n[workspace.dependencies]\npal_a={path="crates/pal_a"}\n')
            for n in "ab": self.w(f"{root}/crates/pal_{n}/src/lib.rs", f"// {'live' if root == self.live else 'green'}\n"); self.man(root, n)
        self.man(self.live, "b", "[dependencies]\npal_a.workspace=true\n")
    def tearDown(self): shutil.rmtree(self.t); P.STATE = self.state
    def w(self, p, s): os.makedirs(os.path.dirname(p), exist_ok=True); f = open(p, "w"); f.write(s); f.close()
    def r(self, p):
        with open(p) as f: return f.read()
    def man(self, root, n, extra=""): self.w(f"{root}/crates/pal_{n}/Cargo.toml", f'[package]\nname="pal_{n}"\nversion="0.1.0"\nedition="2021"\n{extra}')
    def bad(self, n="b"): import manifest_check as M; return M.check_all(self.live).get("pal_" + n, [])
    def stage(self, *cmd, lane="x", **env):
        import sync
        with contextlib.redirect_stderr(io.StringIO()) as e:
            try: d, swap, own = sync.stage(self.live, lane, list(cmd), self.green, {"PAL_SYNC_RETRY": "0", **env}); code = 0
            except SystemExit as x: d, swap, own, code = None, None, None, x.code
        read = lambda n: self.r(f"{d}/crates/pal_{n}/src/lib.rs")[3:-1] if d and os.path.exists(f"{d}/crates/pal_{n}") else None
        return code, swap, read("a"), read("b"), e.getvalue()


class Manifests(Tree):
    def test_missing_files(self):
        self.assertEqual(self.bad(), [])
        for x, everybody in (('[[example]]\nname="v"\n', True), ('[[example]]\nname="v"\npath="examples/v.rs"\n', False), ('[[bin]]\nname="v"\npath="src/v.rs"\n', False), ('[[test]]\nname="v"\n', True), ('[[bench]]\nname="v"\n', True),
                             ('[lib]\npath="src/no.rs"\n', True), ('[dependencies]\nz={path="../z"}\n', True), ('[dependencies]\nz.workspace=true\n', True), ("[dependencies\n", True)):
            with self.subTest(x): self.man(self.live, "b", x); r = self.bad(); self.assertEqual([e for e, _ in r], [everybody], r)
        self.w(self.live + "/crates/pal_b/examples/v.rs", ""); self.man(self.live, "b", '[[example]]\nname="v"\n'); self.assertEqual(self.bad(), [])
        os.makedirs(self.live + "/crates/pal_new"); self.assertEqual(self.bad("new"), [(True, "the folder has no Cargo.toml")])
    def test_the_workspace_is_clean_or_names_the_owner(self):
        import manifest_check as M
        with contextlib.redirect_stdout(io.StringIO()) as o: n = M.report(["pal_core"])
        self.assertIn(n, (0, 1)); self.assertTrue("every manifest" in o.getvalue() or "(" in o.getvalue())


class Sync(Tree):
    def test_only_the_owner_is_stopped(self):
        self.man(self.live, "a", '[[example]]\nname="v"\n')
        c, _, _, _, log = self.stage("cargo", "test", "-p", "pal_a"); self.assertEqual(c, 4); self.assertIn("examples/v.rs", log); self.assertIn("STOPPED", log)
        self.assertEqual(self.stage("cargo", "test", "--workspace")[0], 4); self.assertEqual(self.stage("cargo", "test", lane="pal_a")[0], 4)
        c, swap, a, b, log = self.stage("cargo", "test", "-p", "pal_b"); self.assertEqual((c, swap, a, b), (0, {"pal_a": "green"}, "green", "live"), log); self.assertIn("verified version", log)
    def test_a_harmless_fault_changes_nothing_for_others(self):
        self.man(self.live, "a", '[[example]]\nname="v"\npath="examples/v.rs"\n'); self.assertEqual(self.stage("cargo", "test", "-p", "pal_b")[1:4], ({}, "live", "live")); self.assertEqual(self.stage("cargo", "test", "-p", "pal_a")[0], 4)
    def test_never_verified_crates(self):
        os.makedirs(self.live + "/crates/pal_new/src"); self.assertEqual(self.stage("cargo", "test", "-p", "pal_b")[1], {"pal_new": "omitted"})
        shutil.rmtree(self.green + "/good/crates/pal_a"); self.man(self.live, "a", "[broken\n"); c, *_, log = self.stage("cargo", "test", "-p", "pal_b"); self.assertEqual(c, 4); self.assertIn("does not fit together", log)
    def test_green_base(self):
        g = dict(PAL_BASE="green"); self.assertEqual(self.stage("cargo", "test", "-p", "pal_b", **g)[1:4], ({"pal_a": "green"}, "green", "live")); self.assertEqual(self.stage("cargo", "test", "-p", "pal_b")[1:4], ({}, "live", "live"))
        self.assertEqual(self.stage("cargo", "test", "-p", "pal_b", PAL_LIVE="pal_a", **g)[1:4], ({}, "live", "live")); self.assertEqual(self.stage("x", PAL_BASE="gren")[0], 2)
        shutil.rmtree(self.green); self.assertEqual(self.stage("cargo", "test", "-p", "pal_b", **g)[0], 2)
    def test_a_candidate_copy_is_never_patched(self):
        shutil.copytree(self.live, self.green + "/next"); self.live = self.green + "/next"; self.man(self.live, "a", "[broken\n"); self.assertEqual(self.stage("cargo", "test", "-p", "pal_b", PAL_BASE="green")[0], 4)
    def test_older_content_arrives_with_a_new_time(self):
        import sync; f = self.live + "/crates/pal_a/src/lib.rs"; d = self.t + "/box"; os.makedirs(d); sync.rsync(self.live, d); t = d + "/crates/pal_a/src/lib.rs"; os.utime(t, (2e9, 2e9)); sync.rsync(self.live, d)
        self.assertEqual(os.path.getmtime(t), 2e9); self.w(f, "// LIVE\n"); os.utime(f, (1e9, 1e9)); os.utime(t, (15e8, 15e8)); sync.rsync(self.live, d)      # same size, older than what is there
        self.assertEqual(self.r(t), "// LIVE\n"); self.assertGreater(os.path.getmtime(t), 17e8)


class Stamps(Base):
    def png(self, n, stamp=None):
        import stamp as T; from PIL import Image; p = os.path.join(self.out, n); Image.new("RGB", (64, 40), (90, 120, 60)).save(p)
        if stamp: T.write(p, stamp)
        return p
    def test_hash_vector(self):
        import stamp as T; d = self.out + "/c"; os.makedirs(d + "/src/shaders"); old, P.STATE = P.STATE, self.out
        try:
            for n, s in (("build.rs", "x"), ("src/lib.rs", "fn a() {}\n"), ("src/shaders/m.metal", ""), ("src/.junk", "no")):
                with open(f"{d}/{n}", "w") as f: f.write(s)
            self.assertEqual(T.crate_hash(d), "26aff290d53067f5")
            with open(d + "/src/lib.rs", "w") as f: f.write("fn b() {}\n")
            self.assertNotEqual(T.crate_hash(d), "26aff290d53067f5")
        finally: P.STATE = old
    def test_round_trip(self):
        import stamp as T; from PIL import Image; p = self.png("a.png", dict(v=1, crates={"pal_gear": "1"})); T.write(p, dict(v=1, crates={"pal_gear": "2"})); self.assertEqual(T.read(p)["crates"], {"pal_gear": "2"}); Image.open(p).verify(); self.assertIsNone(T.read(self.png("b.png")))
    def test_visible_includes_the_renderer(self): import stamp as T; self.assertIn("pal_render", T.visible())
    def test_sheet_refuses(self):
        import stamp as T; now = T.live(); good, old = self.png("good.png", dict(v=1, built=1, crates=now)), self.png("old.png", dict(v=1, built=1, crates={**now, "pal_gear": "0" * 16})); bare, out = self.png("bare.png"), self.out + "/s.png"
        lost = self.png("lost.png", dict(v=1, built=1, crates={k: v for k, v in now.items() if k != "pal_gear"})); run = lambda *a: self.tool("image_diff.py", "--sheet", out, *a)
        for p, word in ((old, "pal_gear changed"), (bare, "no stamp"), (lost, "not in the stamp")): c, log = run(good, p, "--visible", "pal_gear"); self.assertEqual(c, 1, log); self.assertIn(word, log); self.assertFalse(os.path.exists(out))
        self.assertEqual(run(old, "--visible", "pal_audio")[0], 0); os.remove(out); c, log = run(good, "--visible", "pal_gear"); self.assertEqual(c, 0, log); self.assertTrue(os.path.exists(out))
        self.assertEqual([run(bare, "--preview")[0], run(old, "--preview")[0]], [0, 1])
    def test_old_captures_do_not_become_goldens(self):
        import stamp as T; q = ("--size", "640x416"); self.assertEqual(self.tool("shots.py", *q)[0], 0); T.write(self.out + "/shots/regression/town.png", dict(v=1, built=1, crates={n: "0" for n in T.live()}))
        c, log = self.tool("shots.py", "--accept"); self.assertEqual(c, 1, log); self.assertIn("town is stale", log)


class Gpu(Base):
    def go(self, *cmd, **env): return subprocess.Popen([TOOLS + "/gpu.sh", *cmd], env={**os.environ, "TMPDIR": self.out, "PAL_GPU_WAIT": "20", **env}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    def test_one_at_a_time(self):
        log = self.out + "/log"; job = 'echo in >> "$0"; sleep .4; echo out >> "$0"'; ps = [self.go("bash", "-c", job, log) for _ in range(4)]
        for p in ps: o = p.communicate(timeout=60)[0]; self.assertEqual(p.returncode, 0, o)
        with open(log) as f: self.assertEqual(f.read().split(), ["in", "out"] * 4)
    def test_nested_codes_and_leftovers(self):
        p = self.go(TOOLS + "/gpu.sh", "bash", "-c", "exit 7"); p.communicate(timeout=30); self.assertEqual(p.returncode, 7); self.assertFalse(os.path.exists(self.out + "/palisade-shots.lock"))
        d = subprocess.Popen(["true"]); d.wait(); os.mkdir(self.out + "/palisade-shots.lock")
        with open(self.out + "/palisade-shots.lock/pid", "w") as f: f.write(str(d.pid))
        p = self.go("true"); p.communicate(timeout=30); self.assertEqual(p.returncode, 0)                 # the holder died
        os.mkdir(self.out + "/palisade-shots.lock")
        with open(self.out + "/palisade-shots.lock/pid", "w") as f: f.write("1")
        p = self.go("true", PAL_GPU_WAIT="1"); p.communicate(timeout=30); self.assertEqual(p.returncode, 5)
    def queue(self):
        r = subprocess.run([sys.executable, "-c", f"import sys, json; sys.path.insert(0, {TOOLS!r}); import pallib as P; print(json.dumps(P.gpu_queue()))"], capture_output=True, text=True, env={**os.environ, "TMPDIR": self.out}); return json.loads(r.stdout)
    def until(self, ok):
        import time; t = time.time()
        while not ok(self.queue()): self.assertLess(time.time() - t, 20, self.queue()); time.sleep(.05)
    def test_first_come_first_served_and_promotion_in_front(self):
        log, stop = self.out + "/log", self.out + "/stop"; job = 'echo $1 >> "$0"'; ps = [self.go("bash", "-c", 'echo hold >> "$0"; while [ ! -e "$1" ]; do sleep .05; done', log, stop)]; self.until(lambda q: q[0])
        for i in range(4): ps.append(self.go("bash", "-c", job, log, str(i))); self.until(lambda q: len(q[1]) == i + 1)
        nxt = os.path.realpath(self.out) + "/next"; shutil.copytree(TOOLS, nxt + "/tools", ignore=shutil.ignore_patterns("tests", "__pycache__")); os.makedirs(nxt + "/target/mac")
        for d in (nxt + "/target/mac/draws", self.out + "/draws"): pathlib.Path(d).write_text('#!/bin/bash\necho $1 >> "$2"\n'); os.chmod(d, 0o755)
        ps.append(self.go(self.out + "/draws", "elsewhere", log)); self.until(lambda q: len(q[1]) == 5)
        ps.append(subprocess.Popen([nxt + "/tools/gpu.sh", "target/mac/draws", "promotion", log], env={**os.environ, "TMPDIR": self.out, "PAL_GREEN": self.out}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)); self.until(lambda q: len(q[1]) == 6)
        h, q = self.queue(); self.assertIn("hold", h["what"]); self.assertGreater(h["since"], 1e9); self.assertTrue(q[0]["front"]); self.assertEqual(q[0]["what"], "target/mac/draws promotion " + log)
        with open(log) as f: self.assertEqual(f.read(), "hold\n")                                    # nobody was interrupted
        pathlib.Path(stop).touch()
        for p in ps: o = p.communicate(timeout=60)[0]; self.assertEqual(p.returncode, 0, o)
        with open(log) as f: self.assertEqual(f.read().split(), ["hold", "promotion", "0", "1", "2", "3", "elsewhere"])
        self.assertEqual(self.queue(), [None, []])
    def test_dead_waiters_and_foreign_holders(self):
        q = self.out + "/palisade-shots.lock.queue"; os.mkdir(q); d = subprocess.Popen(["true"]); d.wait()
        with open(q + "/0-00000000000000000001-1", "w") as f: json.dump({"pid": d.pid, "what": "gone", "since": 1, "front": True}, f)
        pathlib.Path(q + "/0-0-junk").write_text("{"); p = self.go("true"); p.communicate(timeout=30); self.assertEqual(p.returncode, 0)
        os.mkdir(self.out + "/palisade-shots.lock"); s = subprocess.Popen(["sleep", "30"])          # a script with its own mkdir loop leaves only a pid
        pathlib.Path(self.out + "/palisade-shots.lock/pid").write_text(str(s.pid)); self.assertIn("sleep 30", self.queue()[0]["what"]); s.kill(); s.wait()
    def test_no_tool_compiles_here(self):
        """Only check.py names cargo, behind remote.sh, and asset_audit.py, which refuses --local on a Mac."""
        import re; hits = set()
        for n in os.listdir(TOOLS):
            if n.endswith(".py"):
                with open(os.path.join(TOOLS, n)) as f: hits |= {n} if re.search(r'"cargo", (\*|"(build|test|run|check|clippy)")', f.read()) else set()
        self.assertEqual(hits, {"check.py", "asset_audit.py"})


class Box(Base):
    """remote.sh and mac.sh against a stand-in box in a folder (tests/fake_box.sh). PAL_TEST_SCRIPTS=<folder> tries new versions of the two before they go live."""
    def setUp(self):
        super().setUp(); o = os.path.realpath(self.out); self.tree, self.box = o + "/tree", o + "/box"; b, h = o + "/bin", o + "/home"
        for d in (self.box + "/lanes", b, h + "/.palisade/maclib", h + "/.cargo", self.tree + "/crates/pal_x/src", self.tree + "/shots", o + "/tmp"): os.makedirs(d)
        shutil.copytree(TOOLS, self.tree + "/tools", ignore=shutil.ignore_patterns("__pycache__", "tests"))
        for n in ("remote.sh", "mac.sh"):
            if (p := os.environ.get("PAL_TEST_SCRIPTS")) and os.path.exists(f"{p}/{n}"): shutil.copy(f"{p}/{n}", self.tree + "/tools/" + n); os.chmod(self.tree + "/tools/" + n, 0o755)
        w = lambda p, s, x=False: (pathlib.Path(p).write_text(s), os.chmod(p, 0o755 if x else 0o644)); self.w = w
        w(self.box + "/.ready", ""); w(h + "/.palisade/host", "fake\n"); w(h + "/.palisade/key", ""); w(h + "/.cargo/env", ""); w(self.box + "/log", "")
        w(self.tree + "/Cargo.toml", '[workspace]\nmembers = ["crates/*"]\n'); w(self.tree + "/Cargo.lock", ""); w(self.tree + "/crates/pal_x/Cargo.toml", '[package]\nname = "pal_x"\nversion = "0.1.0"\nedition = "2021"\n'); w(self.tree + "/crates/pal_x/src/lib.rs", "// one\n")
        for n in ("ssh", "rsync"): os.symlink(HERE + "/fake_box.sh", f"{b}/{n}")
        os.mkdir(o + "/rbin"); [os.symlink(HERE + "/fake_box.sh", f"{o}/rbin/{n}") for n in ("flock", "timeout", "find")]
        w(o + "/rbin/rustup", "#!/bin/bash\n", True)
        # "compiles" to a pack that says which arguments and which source it was made from
        w(o + "/rbin/cargo", '#!/bin/bash\necho "$*" >> "$FAKE_BOX/builds"; sleep "${SLOW:-0}"; mkdir -p target/x; { echo "$*"; cat crates/pal_x/src/lib.rs; } > target/x/what; echo what > target/x/args; tar -C target/x -czf target/prog what args; echo "{\\"executable\\":\\"$PWD/target/prog\\"}"\n', True)
        w(b + "/xcrun", '#!/bin/bash\n[ "$1" = cc ] || { echo /sdk; exit; }\nwhile [ "$1" != -o ]; do shift; done; { echo "#!/bin/bash"; echo "cat <<X"; cat what; echo X; echo \'echo "args: $*"\'; } > "$2"; chmod +x "$2"\n', True)
        self.env = {**os.environ, "HOME": h, "FAKE_BOX": self.box, "FAKE_BIN": o + "/rbin", "PATH": b + ":" + os.environ["PATH"], "TMPDIR": o + "/tmp", "PYTHONDONTWRITEBYTECODE": "1", "PAL_GREEN": o + "/none"}; [self.env.pop(k, None) for k in ("PAL_LANE", "PAL_BACK", "PAL_BACK_ONLY", "PAL_TOOLS_OUT", "PAL_BASE", "PAL_LIVE")]
    def start(self, tool, *a, **env): return subprocess.Popen([f"{self.tree}/tools/{tool}", *a], env={**self.env, **env}, stdout=subprocess.PIPE, stderr=subprocess.PIPE, stdin=subprocess.DEVNULL, text=True)
    def sh(self, tool, *a, **env): p = self.start(tool, *a, **env); o, e = p.communicate(timeout=60); return p.returncode, o, e
    def shots(self): return sorted(os.path.relpath(os.path.join(d, x), self.tree + "/shots") for d, _, f in os.walk(self.tree + "/shots") for x in f)
    JOB = "mkdir -p shots/t/cache; for f in t/a.png t/r.txt t/scene.bin t/cache/c.png; do echo $f > shots/$f; done; head -c 2000000 /dev/zero > shots/t/big.log"
    def test_brings_back_only_small_things(self):
        os.makedirs(self.box + "/lanes/l/shots"); self.w(self.box + "/lanes/l/shots/old.png", "someone else's")
        c, o, e = self.sh("remote.sh", "bash", "-c", self.JOB, PAL_LANE="l"); self.assertEqual(c, 0, e); self.assertEqual(self.shots(), ["t/a.png", "t/r.txt"], e)
        self.assertIn("STAYED ON THE BOX", e); self.assertIn("scene.bin", e); self.assertIn("(2 files", e); self.assertNotIn("error", e)
        c, o, e = self.sh("remote.sh", "get", "shots/t/scene.bin", PAL_LANE="l"); self.assertEqual(c, 0, e); self.assertIn("t/scene.bin", self.shots()); self.assertNotIn("t/big.log", self.shots())
        self.assertEqual(self.sh("remote.sh", "get", "shots/none", PAL_LANE="l")[0], 1)
    def test_flags_and_exit_codes(self):
        c, o, e = self.sh("remote.sh", "--back", "shots/t/cache", "bash", "-c", self.JOB, PAL_LANE="l"); self.assertEqual((c, self.shots()), (0, ["t/a.png", "t/cache/c.png", "t/r.txt"]), e)
        self.assertEqual((self.sh("remote.sh", "bash", "-c", self.JOB, PAL_LANE="l", PAL_BACK="all")[0], len(self.shots())), (0, 5))
        self.assertEqual(self.sh("remote.sh", "bash", "-c", "exit 7")[0], 7)
        c, o, e = self.sh("remote.sh", "bash", "-c", "mkdir -p shots/pal_app/home/cache; echo x > shots/pal_app/home/cache/m.bin; : -p pal_app -- --bake"); self.assertIn("pal_app/home/cache/m.bin", self.shots(), e)      # the game needs it here
    def test_builds_do_not_swap(self):
        """Two agents, one tree, other features: each path keeps its own program, also while the other one builds."""
        a, b = (self.start("mac.sh", "build", "-p", "pal_x", "--features", f, SLOW="1") for f in ("red", "blue")); out = [p.communicate(timeout=60) for p in (a, b)]; self.assertEqual((a.returncode, b.returncode), (0, 0), out)
        pa, pb = (o.strip() for o, _ in out); self.assertNotEqual(pa, pb); say = lambda p: subprocess.run([p, "hi"], capture_output=True, text=True).stdout
        self.assertIn("--features red", say(pa)); self.assertIn("--features blue", say(pb)); self.assertIn("args: hi", say(pa))
        self.assertEqual(self.sh("mac.sh", "build", "-p", "pal_x", "--features", "red")[1].strip(), pa)
        with open(self.box + "/builds") as f: self.assertEqual(len(f.readlines()), 2)               # nothing changed: no third build
        self.w(self.tree + "/crates/pal_x/src/lib.rs", "// two\n"); c, o, e = self.sh("mac.sh", "run", "-p", "pal_x", "--features", "red", "--", "a b"); self.assertEqual(c, 0, e); self.assertIn("// two", o); self.assertIn("args: a b", o)
        self.assertFalse(os.path.exists(self.env["TMPDIR"] + "/palisade-shots.lock"))
    def test_changed_while_building(self):
        """A program is never filed under sources it was not built from."""
        import time; p = self.start("mac.sh", "build", "-p", "pal_x", SLOW="2"); t = time.time()
        while not os.path.exists(self.box + "/builds") and time.time() - t < 30: time.sleep(.05)
        self.w(self.tree + "/crates/pal_x/src/lib.rs", "// two\n"); o, e = p.communicate(timeout=60); self.assertEqual(p.returncode, 0, e)
        c, o, e = self.sh("mac.sh", "run", "-p", "pal_x"); self.assertIn("// two", o, e)
    def test_run_fetches_what_it_opens(self):
        self.sh("remote.sh", "bash", "-c", self.JOB, PAL_LANE="l"); self.assertNotIn("t/scene.bin", self.shots())
        c, o, e = self.sh("mac.sh", "run", "-p", "pal_x", "--", "shots/t"); self.assertEqual(c, 0, e); self.assertIn("t/scene.bin", self.shots()); self.assertIn("args: shots/t", o)
        c, o, e = self.sh("mac.sh", "run", "-p", "pal_x", "--", "shots/t"); self.assertNotIn("files from lane", e)
    def test_large_files_come_from_a_neighbour_and_take_turns(self):
        other = os.path.dirname(self.tree) + "/other/shots/c"; os.makedirs(other); h = self.env["HOME"] + "/.palisade/"; pathlib.Path(h + "trees").write_text(os.path.dirname(self.tree) + "/other\n")
        for n, x in (("same_0123456789abcdef", "abc"), ("differs_0123456789abcdef", "old"), ("plain", "other scene")): self.w(f"{other}/{n}.bin", x)
        c, o, e = self.sh("remote.sh", "--back", "all", "bash", "-c", "mkdir -p shots/c; printf abc > shots/c/same_0123456789abcdef.bin; printf newer > shots/c/differs_0123456789abcdef.bin; echo mine > shots/c/plain.bin"); self.assertEqual(c, 0, e); self.assertIn("2 large files were already", e)
        self.assertEqual([pathlib.Path(f"{self.tree}/shots/c/{n}.bin").read_text() for n in ("same_0123456789abcdef", "differs_0123456789abcdef")], ["abc", "newer"]); self.assertEqual(pathlib.Path(other + "/differs_0123456789abcdef.bin").read_text(), "old")
        busy = subprocess.Popen(["sleep", "3"]); os.symlink(str(busy.pid), h + "large"); p = self.start("remote.sh", "--back", "all", "bash", "-c", "mkdir -p shots/c; echo x > shots/c/new.bin"); q = self.sh("remote.sh", "bash", "-c", "echo x > shots/small.txt", PAL_LANE="b")
        self.assertIsNone(busy.poll()); self.assertEqual(q[0], 0); self.assertIn("small.txt", self.shots()); self.assertNotIn("c/new.bin", self.shots()); busy.wait(); o, e = p.communicate(timeout=30)
        self.assertEqual(p.returncode, 0, e); self.assertIn("one job at a time", e); self.assertIn("c/new.bin", self.shots()); self.assertFalse(os.path.islink(h + "large"))
    def test_failed_build(self):
        self.w(os.path.dirname(self.box) + "/rbin/cargo", "#!/bin/bash\necho 'error: broken' >&2; exit 101\n", True); c, o, e = self.sh("mac.sh", "run", "-p", "pal_x"); self.assertNotEqual(c, 0); self.assertIn("error: broken", e); self.assertNotIn("args:", o)
        self.assertNotEqual(self.sh("mac.sh", "build", "-p", "pal_x")[0], 0)                        # the lock of the failed one is gone

class Picture(Base):
    """Synthetic masks; the limits were also tried on real good and APP-001 renders (docs/ENGINEERING.md)."""
    def run_it(self, kind, *args):
        env = {**os.environ, "PAL_GREEN": self.out, "TMPDIR": self.out, "PAL_TOOLS_OUT": self.out, "PAL_PICTURE_CMD": shlex.join([sys.executable, HERE + "/fake_views.py", kind])}; os.makedirs(self.out + "/next/crates", exist_ok=True)
        r = subprocess.run([sys.executable, TOOLS + "/picture.py", *(args or [self.out + "/next"])], capture_output=True, text=True, env=env, timeout=120); self.assertFalse(os.path.exists(self.out + "/palisade-shots.lock")); return r.returncode, r.stdout + r.stderr
    def when(self): return os.path.getmtime(self.out + "/picture/about.json")
    def test_missing_things_stop_the_promotion(self):
        c, log = self.run_it("nothing"); self.assertEqual(c, 1, log); self.assertFalse(os.path.exists(self.out + "/picture"))                      # no reference needed to see an empty island
        c, log = self.run_it("good"); self.assertEqual(c, 0, log); t = self.when()
        for kind, word in (("nothing", "at least"), ("no_people", "people"), ("no_leaves", "leaves"), ("half_houses", "houses and props: 5")):
            with self.subTest(kind): c, log = self.run_it(kind); self.assertEqual(c, 1, log); self.assertIn(word, log); self.assertEqual(self.when(), t); self.assertTrue(os.path.exists(self.out + "/picture_new/sheet.png"))
    def test_intended_changes_pass(self):
        self.assertEqual(self.run_it("good")[0], 0)
        for kind in ("recoloured", "moved"):
            with self.subTest(kind): c, log = self.run_it(kind); self.assertEqual(c, 0, log)
    def test_could_not_run_is_not_a_pass(self):
        for kind in ("crash", "no_mask", "no_picture"):
            with self.subTest(kind): self.assertEqual(self.run_it(kind)[0], 2)
        self.assertEqual(self.run_it("good", self.out + "/nowhere")[0], 2)
    def test_accept(self):
        self.assertEqual(self.run_it("good")[0], 0); self.assertEqual(self.run_it("half_houses")[0], 1); self.assertEqual(self.run_it("", "--accept", "ok")[0], 2)
        self.assertEqual(self.run_it("", "--accept", "the town was rebuilt")[0], 0); self.assertEqual(self.run_it("half_houses")[0], 0); self.assertEqual(self.run_it("nothing")[0], 1); self.assertEqual(self.run_it("", "--accept", "an empty island is fine")[0], 1)


class Inbox(unittest.TestCase):
    def setUp(self):
        import time; self.now = time.time(); self.t = tempfile.mkdtemp(); self.d = self.t + "/s"; os.makedirs(self.d + "/subagents"); self.old = os.environ.get("PAL_TRANSCRIPTS"), P.STATE; os.environ["PAL_TRANSCRIPTS"] = self.t
        import inbox; self.store, inbox.STORE = inbox.STORE, self.t + "/state.json"
        for i, depth in (("lead1", 1), ("lead2", 1), ("helper", 2)): self.add(i, dict(type="user", timestamp=self.at(60), message=dict(content="brief"))); P.save_json(f"{self.d}/subagents/agent-{i}.meta.json", dict(description=i, spawnDepth=depth))
        self.add(None, dict(type="user", timestamp=self.at(60), message=dict(content="x")))
    def tearDown(self):
        import inbox; inbox.STORE = self.store; shutil.rmtree(self.t); os.environ.pop("PAL_TRANSCRIPTS"); os.environ.update({"PAL_TRANSCRIPTS": self.old[0]} if self.old[0] else {})
    def at(self, m): import time; return time.strftime("%Y-%m-%dT%H:%M:%S.000Z", time.gmtime(self.now - m * 60))
    def add(self, who, r):
        with open(f"{self.d}/subagents/agent-{who}.jsonl" if who else self.d + ".jsonl", "a") as f: f.write(json.dumps(r) + "\n")
    def send(self, to, text, m, who=None): self.add(who, dict(type="assistant", timestamp=self.at(m), message=dict(content=[dict(type="tool_use", id="t", name="SendMessage", input=dict(to=to, message=text))])))
    def read(self, who, text, m): self.add(who, dict(type="attachment", timestamp=self.at(m), attachment=dict(type="queued_command", prompt=text)))
    def names(self, **k): import inbox; return [(x[0], x[3]) for x in inbox.unread(**k)]
    def test_only_old_unread_messages_of_leads(self):
        self.send("lead1", "Please   stop\nthe roof work", 9); self.send("lead1", "and answer", 8); self.send("lead2", "hello there", 9); self.send("helper", "for the helper", 9, "lead1"); self.send("lead2", "just now", 1); self.read("lead2", "The coordinator sent a message:\nhello there\nAddress this", 8)
        self.assertEqual(self.names(), [("lead1", 2)]); self.assertEqual(sorted(self.names(everybody=True)), [("helper", 1), ("lead1", 2)])
        self.read("lead1", "x\nPlease stop the roof work\n", 1); self.assertEqual(self.names(), [("lead1", 1)]); self.add("lead1", dict(type="user", timestamp=self.at(0), message=dict(content=[dict(type="text", text="The coordinator sent a message while you were working:\nand answer")]))); self.assertEqual(self.names(), [])
    def test_read_before_its_sending_was_seen(self):
        self.names(); self.read("lead1", "late record", 6)
        for _ in range(3): self.assertEqual(self.names(), [])
        self.send("lead1", "late record", 7); self.assertEqual(self.names(), [])                     # the sender's file was written later
    def test_a_reminder_of_older_text_is_not_delivery(self): self.read("lead1", "do it again", 20); self.send("lead1", "do it again", 9); self.assertEqual(self.names(), [("lead1", 1)])
    def test_no_text_is_kept_and_the_blocking_call_is_named(self):
        import inbox; self.send("lead1", "secret plan", 9); self.add("lead1", dict(type="assistant", timestamp=self.at(12), message=dict(content=[dict(type="tool_use", id="b", name="Bash", input={})]))); x = inbox.unread()[0]
        with open(inbox.STORE) as f: self.assertNotIn("secret", f.read())
        self.assertIn("inside one Bash call for 12 min", inbox.line(*x))


if __name__ == "__main__": unittest.main()
