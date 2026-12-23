"""Stand-in for pal_app that honours tools/app_cli.json. $FAKE = ok | slow | crash | panic | hang | leak | changed | nojson | spiky."""
import json, os, signal, sys, time
a, mode = sys.argv[1:], os.environ.get("FAKE", "ok")
val = lambda k: a[a.index(k) + 1]
if "--bench" in a:
    if mode == "crash": os.kill(os.getpid(), signal.SIGSEGV)
    k = 1.2 if mode == "slow" else 1.0; print("[   0.100] info  app: starting")
    if mode != "nojson": print(json.dumps({"frame_ms": {"p50": 11 * k, "p95": 14 * k, "p99": 16 * k, "max": 30}, "cpu_ms": {"p50": 4.0}, "gpu_ms": {"p50": 9 * k}, "dropped_frames": 1, "spikes_over_33ms": 0}, indent=1))
elif "list" in a: print("town         a town\nforest       trees\nunlisted     not in shots.txt")
elif "--headless-shot" in a:
    if mode == "crash": sys.exit(101)
    from PIL import Image, ImageDraw
    w, h = map(int, val("--size").split("x")); im = Image.linear_gradient("L").resize((w, h)).convert("RGB"); d = ImageDraw.Draw(im); d.rectangle([w // 3, h // 3, w // 2, h // 2], fill=(200, 90, 60))
    if mode == "changed" and val("--headless-shot") == "town": d.rectangle([w // 10, h // 10, w // 10 + 90, h // 10 + 90], fill=(40, 200, 60))
    im.save(val("--out"))
elif "--autoplay" in a:
    end, hog = time.time() + float(val("--exit-after")), [bytearray(os.urandom(30_000_000))]
    if mode == "panic": print("thread 'main' panicked at crates/x.rs:1:1: boom", flush=True); sys.exit(101)
    if mode == "crash": os.kill(os.getpid(), signal.SIGBUS)
    while time.time() < end:
        if mode == "hang": time.sleep(60)
        if mode == "leak": hog.append(bytearray(os.urandom(2_000_000)))
        sum(range(20000)); time.sleep(.05)
    print(json.dumps({"matches": 1, "spikes_over_33ms": 500 if mode == "spiky" else 0}))
else: sys.exit(2)
