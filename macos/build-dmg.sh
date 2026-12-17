#!/usr/bin/env bash
set -euo pipefail

APP_NAME="NEGATIVE"
BUNDLE_ID="com.negative.browser"
VERSION="1.4.0"
ARCH="${1:-aarch64-apple-darwin}"

case "$ARCH" in
  aarch64-apple-darwin)
    ARCH_LABEL="aarch64"
    cargo build --release --target aarch64-apple-darwin
    ;;
  x86_64-apple-darwin)
    ARCH_LABEL="x86_64"
    cargo build --release --target x86_64-apple-darwin
    ;;
  universal)
    ARCH_LABEL="universal"
    cargo build --release --target aarch64-apple-darwin
    cargo build --release --target x86_64-apple-darwin
    ;;
  *)
    echo "Unsupported ARCH: $ARCH" >&2
    exit 1
    ;;
esac

APP_DIR="dist/${APP_NAME}.app"
rm -rf "${APP_DIR}" dist/dmg-stage dist/AppIcon.iconset dist/base-icon.png
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

if [ "$ARCH" = "universal" ]; then
  lipo -create -output "${APP_DIR}/Contents/MacOS/${APP_NAME}" \
    "target/aarch64-apple-darwin/release/negative-macos" \
    "target/x86_64-apple-darwin/release/negative-macos"
else
  cp "target/${ARCH}/release/negative-macos" "${APP_DIR}/Contents/MacOS/${APP_NAME}"
fi
chmod +x "${APP_DIR}/Contents/MacOS/${APP_NAME}"

# Generate native macOS AppIcon.icns from repository logo
ICON_SRC="../assets/negative-logo.webp"
if [ ! -f "$ICON_SRC" ] && [ -f "../windows/negative.ico" ]; then
  ICON_SRC="../windows/negative.ico"
fi

if [ -f "$ICON_SRC" ] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  rm -rf dist/AppIcon.iconset dist/base-icon.png
  mkdir -p dist/AppIcon.iconset
  if sips -s format png "$ICON_SRC" --out dist/base-icon.png >/dev/null 2>&1; then
    for sz in 16 32 128 256 512; do
      sips -z "$sz" "$sz" dist/base-icon.png --out "dist/AppIcon.iconset/icon_${sz}x${sz}.png" >/dev/null
      sz2=$((sz * 2))
      sips -z "$sz2" "$sz2" dist/base-icon.png --out "dist/AppIcon.iconset/icon_${sz}x${sz}@2x.png" >/dev/null
    done
    iconutil -c icns dist/AppIcon.iconset -o "${APP_DIR}/Contents/Resources/AppIcon.icns" || true
  fi
fi

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>${APP_NAME}</string>
  <key>CFBundleDisplayName</key><string>${APP_NAME}</string>
  <key>CFBundleIdentifier</key><string>${BUNDLE_ID}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleExecutable</key><string>${APP_NAME}</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

# Ad-hoc sign cleanly for Apple Silicon (M1/M2/M3/M4)
xattr -cr "${APP_DIR}" || true
codesign --force --deep --sign - --timestamp=none "${APP_DIR}"

mkdir -p dist/dmg-stage
cp -R "${APP_DIR}" dist/dmg-stage/
ln -s /Applications dist/dmg-stage/Applications

DMG_NAME="dist/${APP_NAME}-v${VERSION}-macOS-${ARCH_LABEL}.dmg"
hdiutil create -volname "${APP_NAME}" -srcfolder dist/dmg-stage -ov -format UDZO "${DMG_NAME}"
echo "Built: ${DMG_NAME}"
