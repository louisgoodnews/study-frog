# `log_written`

- **Kind:** function
- **Crate:** `studyfrog_debugging`
- **Source:** `src/hook.rs:47`
- **Visibility:** private

## Purpose

Logs a panic whose report was written to `path`. One log call per function keeps clippy's
cognitive complexity low, since each `tracing` macro counts heavily on Linux.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
