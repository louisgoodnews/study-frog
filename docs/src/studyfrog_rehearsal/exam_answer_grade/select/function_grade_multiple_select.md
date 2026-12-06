# `grade_multiple_select`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/exam_answer_grade/select.rs:29`
- **Visibility:** `pub`

## Purpose

Deterministic net partial-credit grading for multiple-select questions:
`max(0, hits - wrong) / correct_count`, rounded to nearest point.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
