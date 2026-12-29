#!/usr/bin/env bash
# Builds an RPM of kirifiles from this tree, for the machine it runs on (x86_64 or aarch64).
# Usage: packaging/linux/build-rpm.sh
# Output: target/linux-rpm/rpmbuild/RPMS/<arch>/kirifiles-<version>-1[.dist].<arch>.rpm
#
# Needs rpmbuild (package rpm-build on Fedora/RHEL) and a working cargo release build.
set -euo pipefail

ROOT="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
cd "$ROOT"

VER="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
# RPM orders a pre-release before the final release with '~' (1.3.0~beta.1 < 1.3.0).
RPMVER="${VER/-/\~}"

scripts/cargo-guard.sh build --release --locked -p rf-app --bin kirifiles

TOP="$ROOT/target/linux-rpm/rpmbuild"
rm -rf "$TOP"
mkdir -p "$TOP"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
install -m 755 target/release/kirifiles "$TOP/SOURCES/kirifiles"
install -m 644 packaging/linux/kirifiles.desktop "$TOP/SOURCES/kirifiles.desktop"
install -m 644 crates/rf-app/assets/kirifiles.png "$TOP/SOURCES/kirifiles.png"
install -m 644 crates/rf-app/assets/kirifiles.svg "$TOP/SOURCES/kirifiles.svg"
install -m 644 packaging/linux/copyright "$TOP/SOURCES/copyright"
install -m 644 THIRD-PARTY-NOTICES.md "$TOP/SOURCES/THIRD-PARTY-NOTICES.md"
tar -cf "$TOP/SOURCES/licenses.tar" licenses LICENSE README.md UPSTREAM.md PRIVACY.md SECURITY.md
cp packaging/linux/kirifiles.spec "$TOP/SPECS/kirifiles.spec"

RPMBUILD_EXTRA=()
if [ -n "${RPM_DIST:-}" ]; then
  RPMBUILD_EXTRA=(--define "dist $RPM_DIST")
fi
rpmbuild -bb \
  --define "_topdir $TOP" \
  --define "rfver $RPMVER" \
  "${RPMBUILD_EXTRA[@]}" \
  "$TOP/SPECS/kirifiles.spec"

find "$TOP/RPMS" -name '*.rpm' -print
