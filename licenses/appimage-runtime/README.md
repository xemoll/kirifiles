# AppImage runtime

The auto-updating Linux AppImage includes the unmodified AppImage type-2 runtime bundled with Velopack 1.2.161, revision `3d17002`. The runtime is a separate executable that mounts or extracts the application payload. It is not linked into Kiri Files. The directory also retains the source and provenance of runtime release `20251108`, used by earlier local packaging checks.

`LICENSE` records the runtime MIT terms and its static dependencies. The accompanying files retain the libfuse LGPL-2.1, squashfuse BSD, musl MIT, zstd BSD, zlib and mimalloc MIT notices. The runtime binary identifies libfuse 3.15.0, zstd 1.5.6 and zlib 1.3.1. musl and mimalloc notice texts were taken from releases 1.2.5 and 2.1.7 respectively. Their exact versions in the prebuilt runtime were not independently established.

The `sources` directory includes the corresponding runtime source, its libfuse 3.15.0 source and squashfuse 0.5.2 source, plus the musl source used for its notice. The libfuse and squashfuse archive checksums match the runtime build recipe. The runtime source includes the libfuse patch, Makefile and build scripts. `provenance.json` records download addresses and hashes.

To replace or relink libfuse, extract the `3d17002` runtime source and dependency archives, apply the supplied runtime patch and follow `BUILD.md` and `scripts/common/install-dependencies.sh` in the runtime source. Build the modified runtime, replace Velopack's corresponding vendor runtime and run the packaging script again. Kiri Files remains a separate payload. Runtime rebuilding was not performed for this distribution.
