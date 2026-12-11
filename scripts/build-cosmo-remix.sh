#!/bin/sh
# Billy's version only (branch `cosmo-remix`, never sent to roflox): builds
# "RB Cosmo Remix.app" with its own icon and bundle id, so it sits
# next to the official RofLoxBox.app. Both use the same library
# (~/Library/Application Support/RofLoxBox); don't run both at once.
#   --install  also copies it to /Applications (replacing an older Cosmo Remix)
#   --dist     for a release: runs on Apple Silicon and Intel Macs, and is
#              packed into a .dmg and .zip in target/dist/
set -eu
INSTALL="${1:-}"
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
NAME="RB Cosmo Remix"
. scripts/cosmo-version.sh
VERSION="$COSMO_REMIX_VERSION"
TARGETS=""
if [ "$INSTALL" = "--dist" ]; then
    TARGETS="aarch64-apple-darwin x86_64-apple-darwin"
fi
BINARIES=target/release/rofloxbox-app
if [ -n "$TARGETS" ]; then
    BINARIES=""
    for target in $TARGETS; do
        cargo build --release -p rofloxbox-app --target "$target"
        BINARIES="$BINARIES target/$target/release/rofloxbox-app"
    done
else
    cargo build --release -p rofloxbox-app
fi
DIST=target/dist
APP="$DIST/$NAME.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
# shellcheck disable=SC2086
lipo -create -output "$APP/Contents/MacOS/RofLoxBox" $BINARIES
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
if [ "$INSTALL" = "--install" ]; then
    rm -rf "/Applications/$NAME.app"
    cp -R "$APP" /Applications/
    echo "Installed /Applications/$NAME.app"
fi
if [ "$INSTALL" = "--dist" ]; then
    FILE=$DIST/RB-Cosmo-Remix-$VERSION-macos
    STAGE=$(mktemp -d)
    trap 'rm -rf "$STAGE"' EXIT
    cp -R "$APP" "$STAGE/"
    ln -s /Applications "$STAGE/Applications"
    rm -f "$FILE.dmg" "$FILE.zip"
    hdiutil create -volname "$NAME $VERSION" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$FILE.dmg" >/dev/null
    ditto -c -k --keepParent "$APP" "$FILE.zip"
    echo "$FILE.dmg"
fi
