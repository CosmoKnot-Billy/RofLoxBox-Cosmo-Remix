#!/bin/sh
# Billy's version only (branch `cosmo-remix`, never sent to roflox): builds
# "RofLoxBox Cosmo Remix.app" with its own icon and bundle id, so it sits
# next to the official RofLoxBox.app. Both use the same library
# (~/Library/Application Support/RofLoxBox); don't run both at once.
#   --install  also copies it to /Applications (replacing an older Cosmo Remix)
set -eu
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
VERSION=$(scripts/version.sh)
NAME="RofLoxBox Cosmo Remix"
cargo build --release -p rofloxbox-app
DIST=target/dist
APP="$DIST/$NAME.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/rofloxbox-app "$APP/Contents/MacOS/RofLoxBox"
cp packaging/cosmo-remix/CosmoRemix.icns "$APP/Contents/Resources/"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>$NAME</string>
    <key>CFBundleDisplayName</key><string>$NAME</string>
    <key>CFBundleIdentifier</key><string>app.rofloxbox.cosmoremix</string>
    <key>CFBundleExecutable</key><string>RofLoxBox</string>
    <key>CFBundleIconFile</key><string>CosmoRemix</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>$VERSION</string>
    <key>CFBundleVersion</key><string>$VERSION</string>
    <key>LSMinimumSystemVersion</key><string>11.0</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.music</string>
    <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "$APP"
codesign --verify --strict "$APP"
echo "Built $APP ($VERSION)"
if [ "${1:-}" = "--install" ]; then
    rm -rf "/Applications/$NAME.app"
    cp -R "$APP" /Applications/
    echo "Installed /Applications/$NAME.app"
fi
