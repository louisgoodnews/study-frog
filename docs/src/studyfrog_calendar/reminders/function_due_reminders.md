# `due_reminders`

- **Kind:** function
- **Crate:** `studyfrog_calendar`
- **Source:** `src/reminders.rs:36`
- **Visibility:** `pub`

## Purpose

Reminders whose time has come and whose occurrence has not ended, minus those already fired. A
reminder that was missed while the app was closed still shows once, as long as the occurrence
has not finished.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
