# `names_chosen`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/xfer_plan.rs:75`
- **Visibility:** private

## Purpose

Whether an item's stack names the chosen stack itself, by its whole path or its last part. Such an
item goes into the chosen stack; a copy of that stack is not nested under it (BUG-0037).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
