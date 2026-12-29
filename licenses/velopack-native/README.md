# Velopack native helpers

Windows Setup, the Windows launcher/updater and Linux UpdateNix come from the official Velopack 1.2.161 NuGet tool package. The package is published at https://www.nuget.org/packages/vpk/1.2.161 and the source at https://github.com/velopack/velopack/tree/1.2.161. `binaries.json` records the package and selected helper hashes. The helpers are separate executables.

`LICENSE` preserves the Velopack MIT license. `inventory.json` records the dependency closure of `velopack_bins` from that tag for Linux musl and Windows MSVC. The inventory conservatively includes build dependencies and dependencies enabled by workspace feature resolution. It is a source-based inventory. The precise feature set used to compile the official prebuilt helpers was not independently reconstructed.

`dependencies` retains package license and notice texts. Five published crates omit a standalone license text and copyright notice. Their directories retain the declared standard license terms, original Cargo metadata and README, and explain this fallback in `NOTICE.md`. Their original `.crate` source archives are retained in `sources`. No copyright holder or year has been invented. `download-provenance.json` identifies additional exact-revision notice downloads.

The helpers' declared permissive-license alternatives are used where available. AppImage runtime and its LGPL-covered libfuse component are described separately in `../appimage-runtime`. The `THIRD_PARTY_NOTICES.md` file also describes Velopack's development tools. Those signing and WiX tools are not included in the Kiri Files application payload.
