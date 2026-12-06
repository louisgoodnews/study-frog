# `move_reviews`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/review_plan/moves.rs:62`
- **Visibility:** `pub`

## Purpose

Make the items due on `to_day` (the start of that local day) in one stack (`None` for the Inbox) and keep
everything else of their schedule there; other stacks' schedules of the same items stay as they are. Items with
no schedule in the stack are left out of the count. A move is undone with [`undo_move`].

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
