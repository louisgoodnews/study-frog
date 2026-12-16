# `start_run`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/rehearse/lifecycle.rs:35`
- **Visibility:** `pub`

## Purpose

Create and store a run: the queue comes from the index, the run id from `ids`, and the shuffle
seed from its random bytes (so a shuffled run can be reproduced from what is stored).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
