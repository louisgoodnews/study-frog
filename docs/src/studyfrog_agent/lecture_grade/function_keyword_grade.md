# `keyword_grade`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/lecture_grade.rs:145`
- **Visibility:** `pub`

## Purpose

Grades `answer` by word overlap with each rubric point, without a model. `caveat` says why no model
was used; the check's own limits are added when it has none of its own.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
