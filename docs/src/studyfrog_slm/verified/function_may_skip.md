# `may_skip`

- **Kind:** function
- **Crate:** `studyfrog_slm`
- **Source:** `src/verified.rs:42`
- **Visibility:** `pub`

## Purpose

Whether the hash may be skipped: the path and the current fingerprint equal the record's, and the check ran more
than [`RACY_WINDOW_NS`] after the file's change time. Any other case must hash the bytes that were read.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
