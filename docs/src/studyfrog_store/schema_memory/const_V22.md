# `V22`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_memory.rs:70`
- **Visibility:** `pub(crate)`

## Purpose

Step 22: the reviews as the screens that count per item see them. A rating given in several stacks is written as
one row per stack; the first row has no `rating_id` and the others carry its id, so the view `review_once` shows
the rating once (the primary stack's row when it took part).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
