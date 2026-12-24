#!/bin/bash
# Checks that this Mac can build and run PALISADE. Read-only. Exit 1 if something required is missing.
. "$(dirname "$0")/_py.sh"
bad=0
if [ -t 1 ]; then G=$'\033[32m'; Y=$'\033[33m'; R=$'\033[31m'; N=$'\033[0m'; else G= Y= R= N=; fi
ok()   { echo "${G}  ok   ${N}$*"; }
warn() { echo "${Y}  warn ${N}$*"; }
fail() { echo "${R}  FAIL ${N}$*"; bad=1; }
sc() { sysctl -n "$1" 2>/dev/null; }

chip="$(sc machdep.cpu.brand_string)"; mem=$(( $(sc hw.memsize) / 1073741824 )); osv="$(sw_vers -productVersion)"
if [ "$(uname -m)" = arm64 ]; then ok "$chip ($(sc hw.model)), $(sc hw.perflevel0.physicalcpu)P+$(sc hw.perflevel1.physicalcpu)E cores"; else fail "Apple silicon is required (got $(uname -m))"; fi
if [ "$mem" -ge 16 ]; then ok "$mem GB memory"; else warn "$mem GB memory; the budgets assume 16"; fi
if [ "${osv%%.*}" -ge 13 ]; then ok "macOS $osv (MetalFX needs 13+)"; else fail "macOS $osv: MetalFX needs 13+"; fi

disp="$(system_profiler SPDisplaysDataType 2>/dev/null)"
metal="$(echo "$disp" | sed -n 's/^ *Metal Support: *//p' | head -1)"
if [ -n "$metal" ]; then ok "$metal, $(echo "$disp" | sed -n 's/^ *Total Number of Cores: *//p' | head -1)-core GPU"; else fail "no Metal device reported"; fi
echo "$disp" | grep -E 'Resolution|UI Looks like' | sed 's/^ */       display: /'
if xcrun -f metal >/dev/null 2>&1 && xcrun metal --version >/dev/null 2>&1; then ok "offline metal compiler present (not used)"; else ok "no offline metal compiler: expected, shaders compile at runtime"; fi

for t in cargo rustc; do if command -v $t >/dev/null; then ok "$($t --version)"; else fail "$t missing"; fi; done
if cargo clippy --version >/dev/null 2>&1; then ok "$(cargo clippy --version)"; else warn "clippy missing: check.sh needs --no-clippy"; fi
if xcrun --show-sdk-path >/dev/null 2>&1; then ok "SDK $(xcrun --show-sdk-version)"; else fail "no macOS SDK (needed to link)"; fi
for l in libmeshopt_cpp.a libring_core_0_17_14_.a; do if [ -s ~/.palisade/maclib/$l ]; then ok "$l is there (the Mac program needs it to link)"; else fail "~/.palisade/maclib/$l is missing: the Mac program does not link (ring: tools/ring_mac.sh)"; fi; done
if (NEED_IMG=1; py -c 'import sys, numpy, PIL; print("  ok   python", sys.version.split()[0], "numpy", numpy.__version__, "Pillow", PIL.__version__)'); then :; else warn "shots.sh and image_diff.py need numpy and Pillow"; fi

free=$(df -g . | awk 'NR==2{print $4}')
if [ "$free" -lt 4 ]; then fail "$free GB free: below the 4 GB floor, stop and prune"; elif [ "$free" -lt 7 ]; then warn "$free GB free"; else ok "$free GB free; target $(du -sh target 2>/dev/null | cut -f1), shots $(du -sh shots 2>/dev/null | cut -f1)"; fi
if pmset -g batt | grep -q 'AC Power'; then ok "on AC power"; else warn "on battery: benchmark numbers will be low"; fi
if [ "$(pmset -g | awk '/lowpowermode/{print $2}')" = 1 ]; then warn "Low Power Mode is on: benchmarks are invalid"; fi
lim="$(pmset -g therm | awk -F= '/CPU_Speed_Limit/{gsub(/ /,"",$2);print $2}')"
if [ -n "$lim" ] && [ "$lim" -lt 100 ]; then warn "thermally limited to $lim%"; else ok "no thermal limit; load $(sc vm.loadavg)"; fi
if [ $bad = 0 ]; then echo "doctor: ready"; else echo "doctor: fix the FAIL lines"; fi
exit $bad
