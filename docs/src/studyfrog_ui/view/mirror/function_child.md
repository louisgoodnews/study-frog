# `child`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/mirror.rs:26`
- **Visibility:** `pub`

## Purpose

A child of `ui` that lays its contents out right to left (aligned to the right), when `rtl`. Use it at the start of
a panel or page closure: `let mut mirrored = mirror::child(ui, rtl); let ui = mirrored.as_mut().unwrap_or(ui);`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
