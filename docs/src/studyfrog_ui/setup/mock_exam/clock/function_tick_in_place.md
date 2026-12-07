# `tick_in_place`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/setup/mock_exam/clock.rs:19`
- **Visibility:** `pub`

## Purpose

Advance the clock of a running exam, in place. When its time runs out, the exam is submitted, as "Finish and
grade" is; the submit takes the state by value, so it is moved out and back here.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
