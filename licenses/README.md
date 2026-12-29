# Third-party licenses and source

`dependencies/inventory.json` lists third-party Rust packages in the Linux and Windows build dependency closures. It includes build dependencies and conservatively includes packages enabled by Cargo feature unification. It is not a list of linked symbols. Package versions and registry checksums are also recorded in the root `Cargo.lock` in the source distribution.

Each package directory contains the license files shipped by its published crate or Git checkout. Missing repository-level files were retrieved from the corresponding source revision where available. `dependencies/download-provenance.json` records those downloads and their SHA-256 checksums.

The published `pathfinder_geometry` 0.5.1, `russh-cryptovec` 0.66.0 and `seahash` 4.1.0 crates do not include separate license files. Their directories supply the license text declared by the package metadata and the available author or copyright attribution. Apache-2.0 is selected for the dual-licensed `pathfinder_geometry` package.

`sources/inventory.json` lists the MPL-2.0 components. Unmodified components are included as their original `.crate` source archives. These are gzip-compressed tar archives and can be extracted with `tar -xzf name.crate`. The modified AAC decoder is supplied as a source directory, including its upstream modification notice. The same modified source is included under `vendor/symphonia-codec-aac` in the application source distribution.

The `flacenc`, `brand-fonts`, `lucide` and `hugeicons` directories contain additional component notices. The embedded Inal Sans font notice and SIL Open Font License are included in the root `THIRD-PARTY-NOTICES.md`.

The `appimage-runtime` directory retains the Linux AppImage runtime notices and corresponding runtime and libfuse sources. It is separate from the Rust dependency inventory.

This collection preserves the available third-party terms and attributions. It does not constitute an independent legal review.
