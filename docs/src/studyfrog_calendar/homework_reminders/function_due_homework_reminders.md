# `due_homework_reminders`

- **Kind:** function
- **Crate:** `studyfrog_calendar`
- **Source:** `src/homework_reminders.rs:38`
- **Visibility:** `pub`

## Purpose

Reminders whose lead time has begun, for items still open and not yet due, minus those already
shown. Only the most specific lead time that has begun is shown: opening the app an hour before a
deadline shows the 2-hour reminder once, not the 24-hour one as well.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
