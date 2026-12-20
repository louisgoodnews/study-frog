# `hint_opened`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/run_card/hint.rs:84`
- **Visibility:** `pub(crate)`

## Purpose

Whether the hint of `item` was opened at some point in the run. Used only for an item never rated; a rated item asks
`rated_step_hinted`, since a hint opened in an earlier step of a requeued item lowers nothing.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
