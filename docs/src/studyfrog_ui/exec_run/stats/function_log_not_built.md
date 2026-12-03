# `log_not_built`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/exec_run/stats.rs:46`
- **Visibility:** private

## Purpose

Logs why the reports were not built (a separate function keeps `reports` below clippy's
complexity limit, which counts each log macro heavily on Linux).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
