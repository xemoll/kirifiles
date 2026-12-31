# Velopack 1.2.161

This directory contains the MIT-licensed `velopack` crate from [crates.io](https://crates.io/crates/velopack/1.2.161). The workspace selects it through `[patch.crates-io]`.

## Changes retained from RustyFiles

- `src/download.rs` uses ureq's platform certificate verifier so system trust settings also apply to update downloads.
- Delta downloads report their progress. The preparation stage sends `PROGRESS_PREPARING` while the full package is reconstructed.
- Failed HTTP responses retain the server's error message.
- `Cargo.toml` uses zip 9. Entry names are handled as fallible values in `src/bundle.rs`.

## Kiri Files changes

- HTTP requests identify the application as KiriFiles.
- Linux packages use `velopack-kirifiles` in the current user's cache. The package directory must belong to that user, have mode `0700` and be a real directory. Application identifiers and cache ownership are checked before use.
- Apply passes the private package directory to UpdateNix through `--packageDir`. The helper's `update.log` is written in the same directory.
- Linux apply runs in silent mode and does not request elevated permissions. The AppImage must be writable by its owner.
- Cached update packages are checked against the feed's size and checksum before reuse. Invalid cache entries are replaced by a verified download.

## Verification

`locator::private_cache_tests` covers directory reuse, permissions, symbolic links and invalid identifiers. `manager::package_cache_tests` covers verified cache reuse, replacement of stale or damaged files and rejection of a corrupt download. The ignored `manager::an_update_from_a_local_feed` test exercises a supplied local feed. Its source describes the required fixture.

When updating Velopack, review these changes against the new implementation and repeat the download, damaged-package rejection and apply/restart checks. The native helpers have separate provenance and notices in [`licenses/velopack-native`](../../licenses/velopack-native).
