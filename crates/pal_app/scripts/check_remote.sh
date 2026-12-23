#!/bin/bash
# Type-check pal_app for macOS on the Linux build box: tools/remote.sh handles sync, this handles the cross target.
# C/C++ dependencies are replaced by empty objects, which is fine because `cargo check` never links.
#   crates/pal_app/scripts/check_remote.sh            (run from anywhere; exit code = cargo's)
cd "$(dirname "$0")/../../.."
# One checkout on the box per copy of the tree: with a shared one, a check of the live tree swapped the sources under a running bake.
PAL_LANE="${PAL_LANE:-pal_app_$(printf %s "$PWD" | shasum | cut -c1-6)}" exec tools/remote.sh bash -c '
S=$PWD/target/fakecc; mkdir -p $S
printf "%s\n" "#!/bin/bash" "while [ \$# -gt 0 ]; do [ \"\$1\" = -o ] && { : > \"\$2\"; exit 0; }; shift; done; exit 0" > $S/cc
printf "%s\n" "#!/bin/bash" "for a in \"\$@\"; do case \$a in *.a) : > \"\$a\"; esac; done; exit 0" > $S/ar; chmod +x $S/cc $S/ar
rustup target add aarch64-apple-darwin >/dev/null 2>&1
export CC_aarch64_apple_darwin=$S/cc CXX_aarch64_apple_darwin=$S/cc AR_aarch64_apple_darwin=$S/ar RANLIB_aarch64_apple_darwin=/bin/true
cargo check -p pal_app --tests --target aarch64-apple-darwin 2>&1'
