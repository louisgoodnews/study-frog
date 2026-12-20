# `insert_review_of`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/reviews.rs:38`
- **Visibility:** `pub`

## Purpose

Append a review made in one stack as part of a rating: `first` is the id of the rating's first row, `None` for
the first. `hinted` records whether the item's hint was opened for that step (DEC-0097). Returns the new row's id.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
