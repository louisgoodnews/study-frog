# `check`

- **Kind:** function
- **Crate:** `studyfrog_debugging`
- **Source:** `src/soft_check.rs:7`
- **Visibility:** `pub`

## Purpose

Logs `message` at error level for `area` when `condition` is false, and returns `condition`.
Unlike `invariant!`, it runs in every build and never panics.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
