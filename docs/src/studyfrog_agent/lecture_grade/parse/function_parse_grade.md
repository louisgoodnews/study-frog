# `parse_grade`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/lecture_grade/parse.rs:27`
- **Visibility:** `pub`

## Purpose

Reads the teacher's reply as a grade. Each rubric point is matched by its text (ignoring case); a
point the reply does not mention is counted as not met. Refused when there is no JSON object, the
summary is blank, or the reply names none of the rubric points. The caller then uses the keyword check.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
