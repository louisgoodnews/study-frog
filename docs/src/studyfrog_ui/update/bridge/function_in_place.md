# `in_place`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/update/bridge.rs:8`
- **Visibility:** `pub(super)`

## Purpose

Hands the state to `by_value` and keeps the state it returns, so the caller holds it in place. The state is
moved out and back once, and the effects come back as they were.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
