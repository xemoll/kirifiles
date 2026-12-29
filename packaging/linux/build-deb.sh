#!/usr/bin/env bash
# Builds a Debian package of kirifiles from this tree, for the machine it runs on (amd64 or arm64).
# Usage: packaging/linux/build-deb.sh
# Output: target/linux-deb/kirifiles_<version>_<amd64|arm64>.deb
set -euo pipefail

ROOT="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
cd "$ROOT"

VER="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
# Debian versions order a pre-release before the final release with '~' (1.3.0~beta.1 < 1.3.0).
DEBVER="${VER/-/\~}"
# The package is for the machine that builds it: cargo builds for the host (issue 3943: arm64 too).
DEBARCH="$(dpkg --print-architecture)"

if [ -z "${KIRI_FILES_BINARY:-}" ]; then
    scripts/cargo-guard.sh build --release --locked -p rf-app --bin kirifiles
    KIRI_FILES_BINARY="${CARGO_TARGET_DIR:-$ROOT/target}/release/kirifiles"
fi
BINARY="$(readlink -f "$KIRI_FILES_BINARY")"
test -x "$BINARY"

OUT_DIR="$ROOT/target/linux-deb"
STAGE="$OUT_DIR/kirifiles_${DEBVER}_${DEBARCH}"
rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" \
         "$STAGE/usr/bin" \
         "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/icons/hicolor/256x256/apps" \
         "$STAGE/usr/share/icons/hicolor/scalable/apps" \
         "$STAGE/usr/share/doc/kirifiles"

install -m 755 "$BINARY" "$STAGE/usr/bin/kirifiles"
install -m 644 packaging/linux/kirifiles.desktop "$STAGE/usr/share/applications/kirifiles.desktop"
install -m 644 crates/rf-app/assets/kirifiles.png "$STAGE/usr/share/icons/hicolor/256x256/apps/kirifiles.png"
install -m 644 crates/rf-app/assets/kirifiles.svg "$STAGE/usr/share/icons/hicolor/scalable/apps/kirifiles.svg"
install -m 644 packaging/linux/copyright "$STAGE/usr/share/doc/kirifiles/copyright"
install -m 644 LICENSE README.md UPSTREAM.md PRIVACY.md SECURITY.md CONTRIBUTING.md THIRD-PARTY-NOTICES.md "$STAGE/usr/share/doc/kirifiles/"
cp -R licenses docs "$STAGE/usr/share/doc/kirifiles/"

SIZE="$(du -sk "$STAGE/usr" | cut -f1)"
GLIBC_MIN="$(readelf --version-info "$BINARY" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -n1)"
: "${GLIBC_MIN:?could not determine the required glibc version}"
cat > "$STAGE/DEBIAN/control" <<EOF
Package: kirifiles
Version: ${DEBVER}
Architecture: ${DEBARCH}
Maintainer: Kiri Files contributors
Installed-Size: ${SIZE}
Depends: libc6 (>= ${GLIBC_MIN#GLIBC_}), libgcc-s1, libxcb1, libxau6, libxdmcp6, libxcb-xkb1, libxkbcommon0, libxkbcommon-x11-0, libbsd0, libmd0, libvulkan1, mesa-vulkan-drivers | vulkan-icd, libwayland-client0, libwayland-egl1, libegl1, fontconfig, fonts-dejavu-core | fonts-noto-core | fonts-liberation2 | fonts-liberation
Recommends: libglib2.0-bin, xdg-utils, gvfs-backends
Section: utils
Priority: optional
Homepage: https://github.com/xemoll/kirifiles
Description: Kiri Files file manager for Linux and Windows
  Tabs, dual panes, archives that open like folders and a preview on Space.
  Based on RustyFiles, with separate settings and private diagnostics.
EOF

dpkg-deb --root-owner-group --build "$STAGE" "$OUT_DIR/kirifiles_${DEBVER}_${DEBARCH}.deb"
echo "Built $OUT_DIR/kirifiles_${DEBVER}_${DEBARCH}.deb"
