# `turn_in`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_submit.rs:27`
- **Visibility:** `pub`

## Purpose

Turns in `text` for `assignment` as `submitter`: the assignee of a solo task, or a member of a group.
The answer is trimmed, stored and locked; a second turn-in is refused and the stored answer is kept.
Returns the owner the answer is filed under. No model is called.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
