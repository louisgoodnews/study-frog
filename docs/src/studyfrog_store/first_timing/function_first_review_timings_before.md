# `first_review_timings_before`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/first_timing.rs:16`
- **Visibility:** `pub`

## Purpose

The first-review timings of the reviews made before the instant `before_ms`: (answer ms, expected ms),
newest first, found among the newest [`MAX_SCANNED`] of those reviews. A replay asks the same question
for the time of each review, so it gets the answer that was current when the review was made.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
