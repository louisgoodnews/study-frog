# `destination`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_plan.rs:82`
- **Visibility:** private

## Purpose

Where an item goes. `None` is "as the file says"; `Some("")` is the vault root (an item with no stack
goes there, and its stack, if it names one, is made at the root); `Some(folder)` puts items in that
folder, nested by their own stack, unless their stack is the chosen one.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
