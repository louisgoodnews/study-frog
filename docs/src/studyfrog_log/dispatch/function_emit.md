# `emit`

- **Kind:** function
- **Crate:** `studyfrog_log`
- **Source:** `src/dispatch.rs:11`
- **Visibility:** `pub`

## Purpose

Emits one record if `level` is enabled. Records above the minimum level are dropped before
anything is copied. Otherwise the record goes into the ring and then to the sink.
Field values are already text; the macros format them with `Display`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
