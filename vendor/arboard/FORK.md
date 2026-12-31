# arboard 3.7.0

This directory contains arboard from revision `5f5c8637911ba219edee619105a19b4f74e66a9f`
of [1Password/arboard](https://github.com/1Password/arboard). It remains available
under MIT or Apache-2.0. Both license files are retained here.

Kiri Files adds Linux access to advertised MIME types and bounded raw clipboard
data. X11 and Wayland can transfer file URI lists and desktop cut markers alongside
text and images. Reads have a size limit and a four-second deadline. X11 INCR reads
validate chunk sizes without reserving memory from the sender's announcement.

The workspace selects this copy through its Cargo patch. Linux integration tests
in `crates/rf-linux/tests/clipboard.rs` exercise separate clipboard processes on
X11 and Wayland. The vendor's `bounded_reads` unit tests cover its read limits.
