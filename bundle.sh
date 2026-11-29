#!/usr/bin/env bash
# Builds "GPUI Calculator.app" and installs it into ~/Applications.
# Usage: ./bundle.sh            build + install
#        ./bundle.sh --no-install   build only (into target/bundle)
set -euo pipefail
cd "$(dirname "$0")"

APP_NAME="GPUI Calculator"
BIN="calculator"
BUNDLE_ID="dev.local.gpui-calculator"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

OUT="target/bundle"
APP="$OUT/$APP_NAME.app"
ICONSET="$OUT/AppIcon.iconset"

echo "==> cargo build --release"
cargo build --release

echo "==> assembling $APP"
rm -rf "$APP" "$ICONSET"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$ICONSET"
cp "target/release/$BIN" "$APP/Contents/MacOS/$BIN"

echo "==> generating icon"
swift scripts/make_icon.swift "$OUT/icon_1024.png"
for s in 16 32 128 256 512; do
  sips -z $s $s "$OUT/icon_1024.png" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d "$OUT/icon_1024.png" --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET"

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>               <string>$APP_NAME</string>
  <key>CFBundleDisplayName</key>        <string>$APP_NAME</string>
  <key>CFBundleExecutable</key>         <string>$BIN</string>
  <key>CFBundleIdentifier</key>         <string>$BUNDLE_ID</string>
  <key>CFBundleIconFile</key>           <string>AppIcon</string>
  <key>CFBundlePackageType</key>        <string>APPL</string>
  <key>CFBundleShortVersionString</key> <string>$VERSION</string>
  <key>CFBundleVersion</key>            <string>$VERSION</string>
  <key>LSMinimumSystemVersion</key>     <string>11.0</string>
  <key>LSApplicationCategoryType</key>  <string>public.app-category.utilities</string>
  <key>NSHighResolutionCapable</key>    <true/>
</dict>
</plist>
EOF

# Ad-hoc signature so macOS treats the bundle as a coherent app.
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || true

if [[ "${1:-}" == "--no-install" ]]; then
  echo "==> built $APP"
  exit 0
fi

DEST="$HOME/Applications"
mkdir -p "$DEST"
pkill -x "$BIN" 2>/dev/null || true
rm -rf "$DEST/$APP_NAME.app"
cp -R "$APP" "$DEST/"
# Tell Launch Services about the new/updated app so Spotlight and the Dock pick it up.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$DEST/$APP_NAME.app" || true
echo "==> installed to $DEST/$APP_NAME.app"
