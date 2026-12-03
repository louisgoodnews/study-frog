# `load_stack_schedules`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/schedule_stacks.rs:43`
- **Visibility:** `pub`

## Purpose

Every scheduled (item, stack). `scheduler_of` names the algorithm a stack uses now; when a pair only has state
from the other algorithm (its stack was switched), that state's due date keeps it scheduled until its next review.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
