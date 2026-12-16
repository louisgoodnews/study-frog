# `create_tracked`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/track/tracked.rs:23`
- **Visibility:** `pub`

## Purpose

Create an item, then give it a board card and, for an item with a due date, a calendar deadline.
The item is kept even when the follow-ups fail; the failures come back as warnings.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
