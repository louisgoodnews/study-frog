# `candidate_retrievability`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/priority_queue.rs:36`
- **Visibility:** `pub`

## Purpose

Computes the retrievability `R(t)` of a candidate item at time `now`.

If FSRS memory state is present, calculates retrievability based on stability and elapsed time.
If the candidate has never been reviewed, defaults to 0.9.
If reviewed without memory state, retrievability drops as overdue/elapsed time increases,
so urgency `(1 - R)` is proportional to elapsed time.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
