#!/bin/sh
# Billy's version only (branch `cosmo-remix`, never sent to roflox): builds
# "RB Cosmo Remix.app" with its own icon and bundle id, so it sits
# next to the official RofLoxBox.app. Both use the same library
# (~/Library/Application Support/RofLoxBox); don't run both at once.
#   --install  also copies it to /Applications (replacing an older Cosmo Remix)
set -eu
INSTALL="${1:-}"
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=11.0
NAME="RB Cosmo Remix"
# Two versions: Cosmo Remix's own (packaging/cosmo-remix/VERSION, bumped by
# hand: 1.1 for fixes, 2.0 for a new feature) and the RofLoxBox it's built
# on (roflox's version at the last upstream/main merged in, counted like
# scripts/version.sh).
COSMO_REMIX_VERSION=$(cat packaging/cosmo-remix/VERSION)
RB_VERSION=""
if BASE=$(git merge-base HEAD upstream/main 2>/dev/null); then
    set -f
    set -- .
    for path in $(grep -v '^#' scripts/not-the-app.txt); do
        set -- "$@" ":(exclude)$path"
    done
    set +f
    RB_VERSION="0.$(($(git rev-list --count "$BASE" -- "$@") + 3)).0"
fi
VERSION="$COSMO_REMIX_VERSION"
export COSMO_REMIX_VERSION RB_VERSION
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
if [ "$INSTALL" = "--install" ]; then
    rm -rf "/Applications/$NAME.app"
    cp -R "$APP" /Applications/
    echo "Installed /Applications/$NAME.app"
fi
