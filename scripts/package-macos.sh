#!/usr/bin/env bash
# Build the macOS package: an app bundle (StudyFrog.app) holding the built binary, and a disk image (.dmg)
# with the app and a link to /Applications. Run on macOS only (uses hdiutil and shasum).
#
#   scripts/package-macos.sh --binary target/release/studyfrog --version 1.0.0 --arch arm64
#
# Inputs: the release binary (built by the caller, for the same architecture as --arch), the version
# (from the workspace package), and the approved icon artwork in packaging/ (see scripts/package-icons.py).
# Output: target/package/StudyFrog-<version>-macos-<arch>.dmg and a .sha256 beside it.
# The app is not signed or notarised: signing needs the owner's Apple developer certificate
# (docs/planning/issues/epics/EPIC-092-*.md, open question). Release notes must say so.
set -euo pipefail
cd "$(dirname "$0")/.."

BINARY=""; VERSION=""; ARCH="arm64"; OUT="target/package"
while [ $# -gt 0 ]; do
  case "$1" in
    --binary) BINARY="$2"; shift 2 ;;
    --version) VERSION="$2"; shift 2 ;;
    --arch) ARCH="$2"; shift 2 ;;
    --out) OUT="$2"; shift 2 ;;
    *) echo "package-macos: unknown argument $1" >&2; exit 2 ;;
  esac
done
if [ -z "$BINARY" ] || [ -z "$VERSION" ]; then
  echo "package-macos: --binary and --version are required" >&2
  exit 2
fi
if [ ! -x "$BINARY" ]; then
  echo "package-macos: $BINARY is not an executable file" >&2
  exit 1
fi

STAGE="$OUT/stage"
APP="$STAGE/StudyFrog.app"
DMG="$OUT/StudyFrog-$VERSION-macos-$ARCH.dmg"
echo "==> assembling $APP"
rm -rf "$STAGE" "$DMG" "$DMG.sha256"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
install -m 755 "$BINARY" "$APP/Contents/MacOS/studyfrog"
sed "s/__VERSION__/$VERSION/g" packaging/macos/Info.plist.in > "$APP/Contents/Info.plist"
python3 scripts/package-icons.py icns packaging "$APP/Contents/Resources/studyfrog.icns"
install -m 644 README.md LICENSE-APACHE LICENSE-MIT CHANGELOG.md "$APP/Contents/Resources/"
if [ -f "docs/RELEASE_NOTES_$VERSION.md" ]; then
  install -m 644 "docs/RELEASE_NOTES_$VERSION.md" "$APP/Contents/Resources/RELEASE_NOTES.md"
fi

echo "==> packing $DMG"
ln -s /Applications "$STAGE/Applications"
hdiutil create -quiet -volname "StudyFrog $VERSION" -srcfolder "$STAGE" -ov -format UDZO "$DMG"
(cd "$OUT" && shasum -a 256 "$(basename "$DMG")" > "$(basename "$DMG").sha256")
rm -rf "$STAGE"
echo "package: ok ($DMG, checksum beside it)"
