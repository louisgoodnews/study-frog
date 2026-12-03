# `grade_choice`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/choice_grade.rs:44`
- **Visibility:** `pub`

## Purpose

Grade `picked` (one flag per option, in option order) against `key`, all-or-nothing.

Single choice uses `SingleSelect`, where exactly one chosen option must be the correct one.
Multiple select uses `MultipleSelect` with the points equal to the correct count, so the
exam's net partial credit is whole-number and full credit means every correct option chosen
and no wrong one: all-or-nothing, as EPIC-072 asks. Returns `None` when the key has no
correct option.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
