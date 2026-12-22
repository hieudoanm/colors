#!/usr/bin/env bash
# Build Colors Vision release binaries and assemble macOS .app bundles
# (arm64 + x86_64) with the bundled icon. Ad-hoc signed — not notarized.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST="$ROOT/target/dist"
# Workspace member: cargo puts artifacts in the workspace-root target dir.
WS_ROOT="$(dirname "$(cargo locate-project --workspace --message-format plain)")"
TARGET_DIR="${CARGO_TARGET_DIR:-$WS_ROOT/target}"
APP_NAME="Colors Vision"
BIN="colors-vision"
BUNDLE_ID="com.open.colors.vision"

cd "$ROOT"

ARCHES=(arm64 x86_64)
triple_for() {
  case "$1" in
    arm64) echo "aarch64-apple-darwin" ;;
    x86_64) echo "x86_64-apple-darwin" ;;
  esac
}

for ARCH in "${ARCHES[@]}"; do
  TRIPLE="$(triple_for "$ARCH")"
  APP="$DIST/stage-$ARCH/$APP_NAME.app"

  rustup target add "$TRIPLE"
  cargo build --release -p colors-vision --target "$TRIPLE"

  rm -rf "$APP"
  mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
  cp "$TARGET_DIR/$TRIPLE/release/$BIN" "$APP/Contents/MacOS/$BIN"
  cp "$ROOT/assets/ColorsVision.icns" "$APP/Contents/Resources/ColorsVision.icns"
  chmod +x "$APP/Contents/MacOS/$BIN"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleDisplayName</key><string>$APP_NAME</string>
  <key>CFBundleExecutable</key><string>$BIN</string>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleIconFile</key><string>ColorsVision</string>
  <key>CFBundleName</key><string>$APP_NAME</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.0.1</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
  <key>NSCameraUsageDescription</key><string>Colors Vision uses the camera to read the colour of objects you point it at.</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST
printf 'APPL????' > "$APP/Contents/PkgInfo"

codesign --force --sign - "$APP"

  echo "Wrote $APP"
done

# Native-arch .app at the stable path for local installs.
NATIVE_ARCH="$(uname -m)"
[ "$NATIVE_ARCH" = "arm64" ] || NATIVE_ARCH="x86_64"
rm -rf "$DIST/$APP_NAME.app"
cp -R "$DIST/stage-$NATIVE_ARCH/$APP_NAME.app" "$DIST/$APP_NAME.app"
echo "Wrote $DIST/$APP_NAME.app ($NATIVE_ARCH)"
