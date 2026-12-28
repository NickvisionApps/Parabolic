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
cp -R "$TARGET_DIR/icon.ico" "$APP_DIR/Contents/Resources/icon.ico"
LOCALIZATIONS="$({ echo en; cat "$ROOT_DIR/resources/po/LINGUAS"; } | sed '/^$/d; s/^zh_CN$/zh-Hans/; s/_/-/g; s|.*|<string>&</string>|' | tr -d '\n')"
sed -e "s|@LOCALIZATIONS@|$LOCALIZATIONS|" -e "s|@VERSION@|$(sed -n 's/^version = "\(.*\)"$/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1)|g" "$ROOT_DIR/resources/macos/Info.plist" > "$APP_DIR/Contents/Info.plist"
if [[ ! -f "$APP_DIR/Contents/Resources/$APP_ID.icns" ]]; then
    ICONSET_DIR="$(mktemp -d)/$APP_ID.iconset"
    mkdir -p "$ICONSET_DIR"
    for SIZE in 16 32 128 256 512; do
        sips -z "$SIZE" "$SIZE" "$ROOT_DIR/resources/$APP_ID.png" --out "$ICONSET_DIR/icon_${SIZE}x${SIZE}.png" > /dev/null
        sips -z "$((SIZE * 2))" "$((SIZE * 2))" "$ROOT_DIR/resources/$APP_ID.png" --out "$ICONSET_DIR/icon_${SIZE}x${SIZE}@2x.png" > /dev/null
    done
    iconutil -c icns "$ICONSET_DIR" -o "$APP_DIR/Contents/Resources/$APP_ID.icns"
fi
if [[ "${PARABOLIC_BUNDLE_ONLY:-}" != "1" ]]; then
    exec "$APP_DIR/Contents/MacOS/parabolic" "$@"
fi
