# `log_rejected`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/choice.rs:131`
- **Visibility:** private

## Purpose

Logs a choice block that did not parse. One log call per function keeps `choice_block` below
clippy's complexity limit, which counts each log macro heavily on Linux.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
