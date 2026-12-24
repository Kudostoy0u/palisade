#!/bin/bash
# The game and every other macOS program, WITHOUT compiling on this Mac: compiled on the AWS box, only linked (about a second) and run here.
#   tools/mac.sh build -p pal_app                          prints the path of the program: use that path
#   tools/mac.sh run   -p pal_app -- --help                build if anything changed, then run (nice 15) once the GPU slot is free
#   tools/mac.sh run   -p pal_render --example view -- ... examples too, also --bin X and --test X; --features as usual. Always release.
#   tools/mac.sh run   -p pal_render --lib            the unit tests inside a crate that is empty on Linux; they must not draw, so they take no GPU slot
# Works in any copy of the tree. PAL_LANE=<name> picks the checkout on the box (default: one per copy).
if [ -f "$(dirname "$0")/_loose.sh" ]; then . "$(dirname "$0")/_loose.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."; W=$PWD
[ "$(uname)" = Darwin ] || { echo "mac.sh runs on the Mac"; exit 2; }
case "${1:-}" in build|run) MODE=$1; shift ;; *) sed -n 2,7p "$0"; exit 2 ;; esac
[ ! -f ~/.palisade/hold.json ] || ( . tools/_py.sh; py tools/hold.py wait local )      # tools/hold.sh quiet
B=(); R=(); seen=0; for a in "$@"; do if [ $seen = 0 ] && [ "$a" = -- ]; then seen=1; elif [ $seen = 1 ]; then R+=("$a"); else [ "$a" = --release ] || B+=("$a"); fi; done
name=; pkg=; p=; for a in ${B[@]+"${B[@]}"}; do case "$p" in --example|--bin|--test) name=$a ;; -p|--package) pkg=$a ;; esac; p=$a; done; name=${name:-$pkg}
C="build"; UNIT=; case " ${B[*]-} " in *" --lib "*) C="test --no-run"; UNIT=1; name=${pkg}_unit ;; esac      # cargo build --lib makes no program
[ -n "$name" ] || { echo "say which crate: -p pal_app"; exit 2; }
L=${PAL_LANE:-mac_$(printf %s "$W" | shasum | cut -c1-8)}; D="$W/target/mac"; mkdir -p "$D" "shots/.mac"
# One folder per set of build arguments: two agents in one tree with other features never swap a program under each other. target/mac/<name> is
# the newest build of that name, whatever its features.
id=$(printf '%s\n' "${B[*]}" | shasum | cut -c1-10); BIN="$D/$id/$name"; mkdir -p "$D/$id"
key() { ( cd "$1"; printf '%s\n' "${B[*]}"; find Cargo.toml Cargo.lock crates -type f \( -name '*.rs' -o -name '*.toml' -o -name '*.metal' -o -name '*.lock' \) -print0 | LC_ALL=C sort -z | xargs -0 shasum ) | shasum | cut -c1-40; }
fresh() { key=$(key .); [ -x "$BIN" ] && [ "$(cat "$BIN.key" 2>/dev/null)" = "$key" ]; }
if ! fresh; then      # an up-to-date program needs no lock
T0=$SECONDS
K="$D/.lock"; until mkdir "$K" 2>/dev/null; do o=$(cat "$K/pid" 2>/dev/null || true); [ -n "$o" ] && ! kill -0 "$o" 2>/dev/null && { rm -rf "$K"; continue; }; sleep 1; done; echo $$ > "$K/pid"; trap 'rm -rf "$K"' EXIT
T1=$SECONDS      # someone may have built exactly this while we waited
if ! fresh; then
  T="shots/.mac/$name-$id.tgz"; rm -f "$T"
  PAL_LANE=$L PAL_BACK_ONLY=$T tools/remote.sh bash -c "set -e; S=\$PWD/target/fakecc; mkdir -p \$S \$S/sdk shots/.mac
printf '%s\n' '#!/bin/bash' 'while [ \$# -gt 0 ]; do [ \"\$1\" = -o ] && { : > \"\$2\"; exit 0; }; shift; done; exit 0' > \$S/cc
printf '%s\n' '#!/bin/bash' 'for a in \"\$@\"; do case \$a in *.a) printf \"!<arch>\\n\" > \"\$a\"; esac; done; exit 0' > \$S/ar
chmod +x \$S/cc \$S/ar tools/maclink.sh; rustup target add aarch64-apple-darwin >/dev/null 2>&1
export CC_aarch64_apple_darwin=\$S/cc CXX_aarch64_apple_darwin=\$S/cc AR_aarch64_apple_darwin=\$S/ar RANLIB_aarch64_apple_darwin=/bin/true
export CARGO_PROFILE_RELEASE_STRIP=none SDKROOT=\$S/sdk CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=\$PWD/tools/maclink.sh
cargo $C --release --target aarch64-apple-darwin --message-format=json-render-diagnostics $(printf '%q ' "${B[@]}") > \$S/out.json
E=\$(grep -o '\"executable\":\"[^\"]*\"' \$S/out.json | tail -1 | cut -d'\"' -f4); [ -n \"\$E\" ]
cp \"\$E\" $T; touch $T" >&2
  [ -s "$T" ] || { echo "mac.sh: no build came back" >&2; exit 1; }
  s=$(key "target/tools/stage/$L"); [ "$s" = "$key" ] || echo "mac.sh: the tree changed meanwhile; this program is the version that was sent, the next call builds again" >&2
  T2=$SECONDS; O="$D/link.$$"; mkdir -p "$O"; tar -xzf "$T" -C "$O"
  ( cd "$O"; A=(); while IFS= read -r l; do A+=("$l"); done < args; xcrun cc "${A[@]}" -isysroot "$(xcrun --show-sdk-path)" ~/.palisade/maclib/*.a -lc++ -o "$name" 2> link.log || { cat link.log >&2; exit 1; } )
  mv -f "$O/$name" "$BIN"; echo "$s" > "$BIN.key"; ln -f "$BIN" "$D/.$name.$$"; mv -f "$D/.$name.$$" "$D/$name"; rm -rf "$O" "$T"
  echo "mac.sh: waited $((T1-T0)) s for another build in this tree, box $((T2-T1)) s, link $((SECONDS-T2)) s" >&2
fi
rm -rf "$K"; trap - EXIT
fi
[ "$MODE" = run ] || { echo "$BIN"; exit 0; }
# Files the program is asked to open (an argument names them or their folder, or its own cache) that a job left on the box are fetched first.
asked() { local f l q a; for f in target/tools/kept/*; do [ -f "$f" ] && l=$(cat "$f") && [ "$l" != here ] || continue; q=$(basename "$f"); q=${q//%//}
  for a in "shots/$pkg/cache" ${R[@]+"${R[@]}"}; do a=${a#"$W/"}; a=${a%/}; if [ "$q" = "$a" ] || [ "${q#"$a"/}" != "$q" ]; then printf '%s\t%s\n' "$l" "$q"; break; fi; done; done; }
N=$(asked)
for l in $(printf '%s\n' "$N" | cut -f1 | sort -u); do F=(); while IFS= read -r q; do F+=("$q"); done < <(printf '%s\n' "$N" | awk -F'\t' -v l="$l" '$1 == l { print $2 }'); PAL_LANE=$l tools/remote.sh get "${F[@]}" >&2 || exit 1; done
G=(tools/gpu.sh); [ -z "$UNIT${PAL_NO_DRAW:-}" ] || G=(); case " ${R[*]-} " in *" --help "*|*" -h "*) G=() ;; esac      # one program at a time draws on this Mac
exec ${G[@]+"${G[@]}"} /usr/bin/nice -n 15 env RAYON_NUM_THREADS="${RAYON_NUM_THREADS:-3}" "$BIN" ${R[@]+"${R[@]}"}
