# `grade_submission`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/classroom_grade.rs:28`
- **Visibility:** `pub`

## Purpose

Grades the turned-in answer of `owner` for `assignment`, records the grade and returns it. The points
are stored as the score out of [`GRADE_MAX`] and the summary as the feedback; the letter is derived
from the points. Refused, with no model call, when the owner does not fit the task's kind, the answer
was never turned in, or it is already graded.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
