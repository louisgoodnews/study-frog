# `assign_task`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_task.rs:40`
- **Visibility:** `pub`

## Purpose

Asks the teacher for one task for `assignees`, stores it and returns its id. The id comes from
`ids`. Refused before any text is sent when the provider may not receive vault text, and before
the model is called when the assignee is not a student or no group can be made. A reply that does
not parse gives the fixed fallback task.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
