# `apply_retention`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/analytics_cmrr.rs:99`
- **Visibility:** `pub`

## Purpose

Write `request_retention = r` into the stack's `_stack.toml` (`folder`) or the vault's `studyfrog.toml` (`None`),
keep everything else in the file, read the settings again and return the refreshed vault.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
