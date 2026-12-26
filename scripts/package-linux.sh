#!/usr/bin/env bash
# Developed by Yeasin Arafat Sadiq — https://sadiqtbh.dev
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
VERSION="1.0.0"
ARCH="x86_64"
DIST="$ROOT/dist"
STAGE="$DIST/stage-linux"
rm -rf "$STAGE"
mkdir -p "$STAGE/usr/bin" "$STAGE/usr/share/applications" "$STAGE/usr/share/icons/hicolor" "$DIST"

cargo build --release

install -m 755 "$ROOT/target/release/librepix" "$STAGE/usr/bin/librepix"
install -m 644 "$ROOT/packaging/linux/librepix.desktop" "$STAGE/usr/share/applications/librepix.desktop"

for size in 16 32 64 128 256 512; do
  dir="$STAGE/usr/share/icons/hicolor/${size}x${size}/apps"
  mkdir -p "$dir"
  cp "$ROOT/assets/brand/librepix-icon-${size}.png" "$dir/librepix.png"
done
mkdir -p "$STAGE/usr/share/icons/hicolor/scalable/apps"
cp "$ROOT/assets/brand/librepix-icon.svg" "$STAGE/usr/share/icons/hicolor/scalable/apps/librepix.svg"

TAR="$DIST/librepix-${VERSION}-linux-${ARCH}.tar.gz"
tar -C "$STAGE/usr/bin" -czf "$TAR" librepix

DEBROOT="$DIST/deb"
rm -rf "$DEBROOT"
mkdir -p "$DEBROOT/DEBIAN"
cp -a "$STAGE/usr" "$DEBROOT/usr"
cat > "$DEBROOT/DEBIAN/control" <<EOF
Package: librepix
Version: ${VERSION}
Section: graphics
Priority: optional
Architecture: amd64
Maintainer: Yeasin Arafat Sadiq <mail@sadiqtbh.dev>
Homepage: https://librepix.sadiqtbh.app
Description: LibrePix native photo and image editor
 Developed by Yeasin Arafat Sadiq.
EOF
dpkg-deb --build "$DEBROOT" "$DIST/librepix_${VERSION}_amd64.deb"

echo "Wrote $TAR"
echo "Wrote $DIST/librepix_${VERSION}_amd64.deb"
