#!/bin/bash
# Build dist/PALISADE.app (release binary, Info.plist, generated icon, ad-hoc signature). Nothing is uploaded or installed.
#   tools/bundle.sh [--no-build]        compiled on the build box by tools/mac.sh, linked and packed here
set -euo pipefail
cd "$(dirname "$0")/.."
build=1
for a in "$@"; do case "$a" in --no-build) build=0;; *) echo "usage: tools/bundle.sh [--no-build]" >&2; exit 2;; esac; done
free=$(df -g . | awk 'NR==2 {print $4}'); [ "$free" -ge 4 ] || { echo "only ${free} GB free: stopping" >&2; exit 3; }
bin="target/mac/pal_app"; if [ "$build" = 1 ]; then bin=$(tools/mac.sh build -p pal_app); fi
 [ -x "$bin" ] || { echo "$bin not found; build first" >&2; exit 1; }
version=$("$bin" --version | awk '{print $2}')
app=dist/PALISADE.app; tmp=$(mktemp -d "${TMPDIR:-/tmp}/palbundle.XXXXXX"); trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/PALISADE.app/Contents/MacOS" "$tmp/PALISADE.app/Contents/Resources" "$tmp/icon.iconset"
"$bin" --write-icon "$tmp/icon.iconset"
iconutil -c icns "$tmp/icon.iconset" -o "$tmp/PALISADE.app/Contents/Resources/AppIcon.icns"
cp "$bin" "$tmp/PALISADE.app/Contents/MacOS/PALISADE"; strip -x "$tmp/PALISADE.app/Contents/MacOS/PALISADE" 2>/dev/null || true
printf 'APPL????' > "$tmp/PALISADE.app/Contents/PkgInfo"
cat > "$tmp/PALISADE.app/Contents/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>PALISADE</string>
  <key>CFBundleDisplayName</key><string>PALISADE</string>
  <key>CFBundleIdentifier</key><string>local.palisade.game</string>
  <key>CFBundleExecutable</key><string>PALISADE</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.action-games</string>
  <key>LSArchitecturePriority</key><array><string>arm64</string></array>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
  <key>LSSupportsGameMode</key><true/>
  <key>GCSupportsGameMode</key><true/>
  <key>GCSupportsControllerUserInteraction</key><true/>
</dict></plist>
P
plutil -lint "$tmp/PALISADE.app/Contents/Info.plist" >/dev/null
codesign --force --sign - "$tmp/PALISADE.app" 2>/dev/null || echo "warning: ad-hoc signing failed" >&2
mkdir -p dist; rm -rf "$app"; mv "$tmp/PALISADE.app" "$app"
echo "$app $(du -sh "$app" | cut -f1) version $version"
