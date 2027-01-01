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
rm -rf "${APP_DIR}" dist/dmg-stage dist/AppIcon.iconset dist/base-icon.png dist/rw.dmg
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

# Ad-hoc sign cleanly for Apple Silicon & Intel
xattr -cr "${APP_DIR}" || true
codesign --force --deep --sign - --timestamp=none "${APP_DIR}"

# Build Chrome-style minimalist DMG installer stage (white background + soft blue drop zone + arrow)
mkdir -p dist/dmg-stage/.background
cp -R "${APP_DIR}" dist/dmg-stage/
ln -s /Applications dist/dmg-stage/Applications

if command -v swift >/dev/null 2>&1; then
  swift - <<'SWIFT' || true
import AppKit

let w: CGFloat = 540
let h: CGFloat = 440
let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil,
    pixelsWide: Int(w * 2),
    pixelsHigh: Int(h * 2),
    bitsPerSample: 8,
    samplesPerPixel: 4,
    hasAlpha: true,
    isPlanar: false,
    colorSpaceName: .deviceRGB,
    bytesPerRow: 0,
    bitsPerPixel: 0
)!
rep.size = NSSize(width: w, height: h)

NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)

// Pure clean white background (Chrome DMG style)
NSColor.white.setFill()
NSRect(x: 0, y: 0, width: w, height: h).fill()

// Soft blue-lavender rounded drop zone card at the bottom (Cocoa y=0 is bottom)
let boxRect = NSRect(x: 92, y: 34, width: 356, height: 174)
let boxPath = NSBezierPath(roundedRect: boxRect, xRadius: 8, yRadius: 8)
NSColor(calibratedRed: 0.855, green: 0.886, blue: 0.969, alpha: 1.0).setFill()
boxPath.fill()

// Crisp white downward arrow entering the top center of the drop zone
let arrow = NSBezierPath()
let cx: CGFloat = w / 2.0
let topY: CGFloat = 212
let shaftW: CGFloat = 34
let headW: CGFloat = 78
let shaftBottom: CGFloat = 184
let tipY: CGFloat = 152
arrow.move(to: NSPoint(x: cx - shaftW / 2, y: topY))
arrow.line(to: NSPoint(x: cx + shaftW / 2, y: topY))
arrow.line(to: NSPoint(x: cx + shaftW / 2, y: shaftBottom))
arrow.line(to: NSPoint(x: cx + headW / 2, y: shaftBottom))
arrow.line(to: NSPoint(x: cx, y: tipY))
arrow.line(to: NSPoint(x: cx - headW / 2, y: shaftBottom))
arrow.line(to: NSPoint(x: cx - shaftW / 2, y: shaftBottom))
arrow.close()
NSColor.white.setFill()
arrow.fill()

NSGraphicsContext.restoreGraphicsState()

if let png = rep.representation(using: .png, properties: [:]) {
    try? png.write(to: URL(fileURLWithPath: "dist/dmg-stage/.background/dmg-bg.png"))
}
SWIFT
fi

DMG_NAME="dist/${APP_NAME}-v${VERSION}-macOS-${ARCH_LABEL}.dmg"
rm -f "${DMG_NAME}" dist/rw.dmg

hdiutil create -volname "${APP_NAME}" -srcfolder dist/dmg-stage -ov -format UDRW dist/rw.dmg
MOUNT_DIR="/Volumes/${APP_NAME}"
if [ -d "${MOUNT_DIR}" ]; then
  hdiutil detach "${MOUNT_DIR}" -force || true
fi
hdiutil attach dist/rw.dmg -readwrite -noverify -noautoopen -mountpoint "${MOUNT_DIR}"

if [ -f "${MOUNT_DIR}/.background/dmg-bg.png" ]; then
  osascript <<EOF || true
tell application "Finder"
  tell disk "${APP_NAME}"
    open
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set the bounds of container window to {220, 140, 760, 580}
    set viewOptions to the icon view options of container window
    set arrangement of viewOptions to not arranged
    set icon size of viewOptions to 112
    set text size of viewOptions to 13
    set background picture of viewOptions to file ".background:dmg-bg.png"
    set position of item "${APP_NAME}.app" of container window to {270, 120}
    set position of item "Applications" of container window to {270, 325}
    close
    open
    update without registering applications
    delay 2
    close
  end tell
end tell
EOF
fi

sync
hdiutil detach "${MOUNT_DIR}" -force || true
hdiutil convert dist/rw.dmg -format UDZO -imagekey zlib-level=9 -o "${DMG_NAME}"
rm -f dist/rw.dmg
echo "Built: ${DMG_NAME}"
