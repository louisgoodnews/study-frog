# `assign_deck`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/format_compare.rs:54`
- **Visibility:** `pub`

## Purpose

Assign formats to the deck's items that have none yet, seeded with `seed` and logged with it. Items already
assigned keep their format. Returns every logged assignment of the deck, or `None` when the comparison is off
(nothing is assigned then).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
