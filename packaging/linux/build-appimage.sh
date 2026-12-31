#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
cd "$ROOT"
VER="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
VPK="${VPK:-vpk}"
"$VPK" --help | grep -F 'CLI 1.2.161' >/dev/null
case "$(uname -m)" in
    x86_64) RUNTIME=linux-x64 ;;
    aarch64) RUNTIME=linux-arm64 ;;
    *) echo 'Only x86_64 and aarch64 are supported' >&2; exit 1 ;;
esac
if [ -z "${KIRI_FILES_BINARY:-}" ]; then
    scripts/cargo-guard.sh build --release --locked -p rf-app --bin kirifiles
    KIRI_FILES_BINARY="${CARGO_TARGET_DIR:-$ROOT/target}/release/kirifiles"
fi
BINARY="$(readlink -f "$KIRI_FILES_BINARY")"
test -x "$BINARY"
OUT_DIR="${KIRI_FILES_RELEASE_DIR:-$ROOT/target/linux-appimage}"
mkdir -p "$OUT_DIR"
OUT_DIR="$(readlink -f "$OUT_DIR")"
STAGE="$(mktemp -d "$OUT_DIR/.appdir.XXXXXXXX")"
trap 'rm -rf -- "$STAGE"' EXIT
APPDIR="$STAGE/KiriFiles.AppDir"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" \
    "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
    "$APPDIR/usr/share/icons/hicolor/scalable/apps" "$APPDIR/usr/share/doc/kirifiles"
install -m 755 "$BINARY" "$APPDIR/usr/bin/kirifiles"
install -m 644 crates/rf-app/assets/kirifiles.png "$APPDIR/kirifiles.png"
cp "$APPDIR/kirifiles.png" "$APPDIR/.DirIcon"
cp "$APPDIR/kirifiles.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/kirifiles.png"
install -m 644 crates/rf-app/assets/kirifiles.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/kirifiles.svg"
install -m 644 packaging/linux/kirifiles.desktop "$APPDIR/kirifiles.desktop"
cp "$APPDIR/kirifiles.desktop" "$APPDIR/usr/share/applications/kirifiles.desktop"
install -m 644 packaging/linux/copyright LICENSE README.md UPSTREAM.md PRIVACY.md SECURITY.md CONTRIBUTING.md THIRD-PARTY-NOTICES.md "$APPDIR/usr/share/doc/kirifiles/"
cp -R licenses docs "$APPDIR/usr/share/doc/kirifiles/"
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
export PATH="$HERE/usr/bin:$PATH"
exec "$HERE/usr/bin/kirifiles" "$@"
EOF
chmod 755 "$APPDIR/AppRun"
"$VPK" '[linux]' pack --packId kirifiles --packVersion "$VER" --packTitle 'Kiri Files' \
    --packAuthors 'Kiri Files contributors, RustyFiles contributors' --packDir "$APPDIR" \
    --mainExe kirifiles --runtime "$RUNTIME" --channel linux --outputDir "$OUT_DIR" \
    --delta None --skip-updates --yes
python3 packaging/prepare_release.py "$OUT_DIR" linux "$VER"
python3 packaging/verify_release.py "$OUT_DIR" linux "$VER"
