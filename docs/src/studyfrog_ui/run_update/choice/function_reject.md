# `reject`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/run_update/choice.rs:149`
- **Visibility:** private

## Purpose

Logs why a choice message was ignored and returns the state unchanged. Keeping the log call
here keeps `update` and `submit` below clippy's complexity limit.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
