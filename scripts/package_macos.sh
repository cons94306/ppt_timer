#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

APP_NAME="PPT Timer"
BUNDLE_DIR="target/release/${APP_NAME}.app"
CONTENTS_DIR="${BUNDLE_DIR}/Contents"
MACOS_DIR="${CONTENTS_DIR}/MacOS"
RESOURCES_DIR="${CONTENTS_DIR}/Resources"

echo "Building macOS release binary..."
cargo build --release

rm -rf "$BUNDLE_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

cp target/release/ppt_timer "$MACOS_DIR/ppt_timer"
chmod +x "$MACOS_DIR/ppt_timer"

# Convert app_icon.ico -> AppIcon.icns using sips + iconutil
ICONSET_DIR="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$ICONSET_DIR"
BASE_PNG="$(mktemp).png"
sips -s format png app_icon.ico --out "$BASE_PNG" >/dev/null 2>&1

for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$BASE_PNG" --out "${ICONSET_DIR}/icon_${size}x${size}.png" >/dev/null 2>&1
    double=$((size * 2))
    sips -z "$double" "$double" "$BASE_PNG" --out "${ICONSET_DIR}/icon_${size}x${size}@2x.png" >/dev/null 2>&1
done

iconutil -c icns "$ICONSET_DIR" -o "${RESOURCES_DIR}/AppIcon.icns"
rm -rf "$(dirname "$ICONSET_DIR")" "$BASE_PNG"

cat > "${CONTENTS_DIR}/Info.plist" << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>PPT Timer</string>
    <key>CFBundleDisplayName</key>
    <string>PPT Timer</string>
    <key>CFBundleIdentifier</key>
    <string>com.cons94306.ppt-timer</string>
    <key>CFBundleVersion</key>
    <string>4.0.0</string>
    <key>CFBundleShortVersionString</key>
    <string>4.0.0</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleExecutable</key>
    <string>ppt_timer</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
</dict>
</plist>
EOF

echo "Packaged: ${BUNDLE_DIR}"
