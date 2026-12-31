#!/usr/bin/env bash
set -euo pipefail
BINARY="$1"
shift
if [[ "$(basename "$BINARY")" != "parabolic" ]]; then
    exec "$BINARY" "$@"
fi
APP_ID="org.nickvision.tubeconverter"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TARGET_DIR="$(cd "$(dirname "$BINARY")" && pwd)"
APP_DIR="$TARGET_DIR/Parabolic.app"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"
cp "$BINARY" "$APP_DIR/Contents/MacOS/parabolic"
rm -rf "$APP_DIR/Contents/Resources/locale" "$APP_DIR/Contents/Resources/plugins"
cp -R "$TARGET_DIR/locale" "$APP_DIR/Contents/Resources/locale"
cp -R "$TARGET_DIR/plugins" "$APP_DIR/Contents/Resources/plugins"
LOCALIZATIONS="$({ echo en; cat "$ROOT_DIR/resources/po/LINGUAS"; } | sed '/^$/d; s/^zh_CN$/zh-Hans/; s/_/-/g; s|.*|<string>&</string>|' | tr -d '\n')"
VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1)"
ICON="$APP_ID"
if [[ "$VERSION" == *-* ]]; then
    ICON="$APP_ID-devel"
fi
sed -e "s|@ICON@|$ICON|g" -e "s|@LOCALIZATIONS@|$LOCALIZATIONS|" -e "s|@VERSION@|$VERSION|g" "$ROOT_DIR/resources/macos/Info.plist" > "$APP_DIR/Contents/Info.plist"
xcrun actool "$ROOT_DIR/resources/macos/$ICON.icon" --compile "$APP_DIR/Contents/Resources" --app-icon "$ICON" --platform macosx --minimum-deployment-target 26.0 --output-partial-info-plist "$(mktemp -d)/Info.plist" --errors --warnings --output-format human-readable-text
if [[ "${PARABOLIC_BUNDLE_ONLY:-}" != "1" ]]; then
    exec "$APP_DIR/Contents/MacOS/parabolic" "$@"
fi
