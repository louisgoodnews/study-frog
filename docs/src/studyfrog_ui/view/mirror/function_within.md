# `within`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/mirror.rs:82`
- **Visibility:** `pub`

## Purpose

Runs `add` in a right-to-left child when `rtl`, or directly in `ui` otherwise. Unlike [`child`], the child's height
counts toward `ui`, so a top or bottom panel takes the height of its contents (BUG-0074).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
