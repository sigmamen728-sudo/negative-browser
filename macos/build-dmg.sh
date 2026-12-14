#!/usr/bin/env bash
set -euo pipefail

APP_NAME="NEGATIVE"
BUNDLE_ID="com.negative.browser"
VERSION="0.1.0"
ARCH="${1:-aarch64-apple-darwin}"

cargo build --release --target "$ARCH"

APP_DIR="dist/${APP_NAME}.app"
rm -rf dist
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

cp "target/${ARCH}/release/negative-macos" "${APP_DIR}/Contents/MacOS/${APP_NAME}"
chmod +x "${APP_DIR}/Contents/MacOS/${APP_NAME}"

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
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

codesign --force --deep --sign - "${APP_DIR}"

mkdir -p dist/dmg-stage
cp -R "${APP_DIR}" dist/dmg-stage/
ln -s /Applications dist/dmg-stage/Applications

DMG_NAME="dist/${APP_NAME}-macOS-${ARCH}.dmg"
hdiutil create -volname "${APP_NAME}" -srcfolder dist/dmg-stage -ov -format UDZO "${DMG_NAME}"
echo "Built: ${DMG_NAME}"
