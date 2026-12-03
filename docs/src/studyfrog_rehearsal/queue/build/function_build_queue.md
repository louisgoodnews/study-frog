# `build_queue`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/queue/build.rs:17`
- **Visibility:** `pub`

## Purpose

Build the queue for `plan`. Every order except `Due` goes through the whole filtered list;
`Due` also applies the daily `budgets`. The result is capped at `plan.limit` and shuffled when
the plan asks for it.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
