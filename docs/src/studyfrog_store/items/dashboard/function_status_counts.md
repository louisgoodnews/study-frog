# `status_counts`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/items/dashboard.rs:38`
- **Visibility:** `pub`

## Purpose

How many items of the stack in `folder` and of every stack below it are in each status, in menu order.
The status is the stored one, else `learning` for an item with a review and `new` for one without
(the same rule as [`studyfrog_core::status::effective_status`]).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
