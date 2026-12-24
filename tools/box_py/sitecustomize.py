"""Loaded by every script that tools/remote_py.sh starts on the build box."""
import os
_n = int(os.environ.get("PAL_PY_CPUS") or 12); os.cpu_count = lambda: _n      # multiprocessing and thread pools size themselves by this
if hasattr(os, "process_cpu_count"): os.process_cpu_count = os.cpu_count
try:
    from PIL import ImageFont as F
    _t = F.truetype
    def truetype(font=None, size=10, *a, **k):
        """The box has no fonts: Pillow's own one stands in, about as wide. Labels look slightly different from the Mac, drawings do not."""
        try: return _t(font, size, *a, **k)
        except OSError: return F.load_default(size)
    F.truetype = truetype
except ImportError: pass
