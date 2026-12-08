# `log_reply`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/control_log.rs:52`
- **Visibility:** `pub`

## Purpose

The answer to a `log` request. `scoped` is true on a script's own socket, which may not change the
process-wide rules (DEC-0048); `handle` is `None` when logging did not start.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
