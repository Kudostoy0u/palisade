#!/bin/bash
# Compile the Apple silicon beta. Reuse only matching baked assets.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
export PALISADE_LOBBY_URL="${PALISADE_LOBBY_URL-https://23.23.196.65/}"
export PALISADE_LOBBY_CA="${PALISADE_LOBBY_CA-$PWD/tools/lobby18/beta.pem}"
mkdir -p dist
dest="dist/PALISADE Build 18.app"
[[ ! -e "$dest" ]] || { echo "Move the existing $dest first."; exit 1; }
cargo build --release --locked -p pal_app -p pal_server
bin="${CARGO_TARGET_DIR:-target}/release"
base="${PALISADE_BASE:-/Applications/PALISADE.app}/Contents/Resources/content"
d=$(mktemp -d "$PWD/dist/.beta.XXXXXX")
export PALISADE_HOME="${PAL18_CACHE:-$d/work}"
cache="$PALISADE_HOME/cache"
mkdir -p "$cache"
"$bin/pal_app" --content-list > "$d/manifest"
while read -r f; do
    if [[ -e "$base/$f" && ! -e "$cache/$f" ]]; then cp -cR "$base/$f" "$cache/" || cp -R "$base/$f" "$cache/"; fi
    if [[ "$f" == hero_* && ! -e "$cache/$f" ]]; then
        echo "Set PALISADE_BASE to the unpacked beta app for $f"; exit 1
    fi
done < "$d/manifest"
"$bin/pal_app" --bake --mute --verbose
c="$d/PALISADE.app/Contents"
mkdir -p "$c/MacOS" "$c/Resources/content/loading"
cp tools/macos/{Info.plist,PkgInfo} "$c/"
cp tools/macos/AppIcon.icns THIRD_PARTY_NOTICES.txt "$c/Resources/"
cp "$bin/pal_app" "$c/MacOS/PALISADE"
while read -r f; do cp -cR "$cache/$f" "$c/Resources/content/"; done < "$d/manifest"
cp art/loading/*.jpg "$c/Resources/content/loading/"
echo 'Build 18 Beta' > "$c/Resources/content/release.txt"
if [[ -n "${SIGN_ID:-}" ]]; then
    codesign --timestamp --options runtime --force --sign "$SIGN_ID" "$d/PALISADE.app"
else
    codesign --force --sign - "$d/PALISADE.app"
fi
codesign --verify --strict "$d/PALISADE.app"
mv "$d/PALISADE.app" "$dest"
if [[ -z "${PAL18_CACHE:-}" ]]; then rm -r "$d/work"; fi
rm "$d/manifest"
rmdir "$d"
