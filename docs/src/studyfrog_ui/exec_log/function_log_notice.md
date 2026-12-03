# `log_notice`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/exec_log.rs:10`
- **Visibility:** `pub(crate)`

## Purpose

Add a notice to the application log. A worker without a log directory, or a log that cannot be
written, is ignored: logging must never get in the way of the work.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
