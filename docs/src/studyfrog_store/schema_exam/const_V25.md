# `V25`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_exam.rs:5`
- **Visibility:** `pub(crate)`

## Purpose

The `run` table is rebuilt (a CHECK cannot change in place; no table refers to it) so its mode may be
`exam`; every row is kept. `exam_result` holds one graded result per exam run; it is history, not derived.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
