# `reject`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/run_update/choice_apply.rs:56`
- **Visibility:** private

## Purpose

Logs why a choice message was ignored and returns no effects. Keeping the log call here keeps `apply` and
`submit` below clippy's complexity limit.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
