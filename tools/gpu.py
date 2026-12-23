"""See tools/gpu.sh. Commands run from the workspace root."""
import os, signal, subprocess, sys
import pallib as P

try:
    with P.gpu_slot(wait=float(os.environ.get("PAL_GPU_WAIT", 1800)), what=sys.argv[1:]):
        p = subprocess.Popen(sys.argv[1:])
        for s in (signal.SIGINT, signal.SIGTERM): signal.signal(s, lambda n, _: p.send_signal(n))      # the slot is released only when the command has ended
        code = p.wait()
except TimeoutError as e: P.fail(str(e)); sys.exit(5)
except OSError as e: P.fail(f"{sys.argv[1]}: {e.strerror}"); sys.exit(127)
sys.exit(code if code >= 0 else 128 - code)
