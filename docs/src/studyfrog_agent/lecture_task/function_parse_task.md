# `parse_task`

- **Kind:** function
- **Crate:** `studyfrog_agent`
- **Source:** `src/lecture_task.rs:76`
- **Visibility:** `pub`

## Purpose

Reads the teacher's reply as one task of the `expected` mode. The JSON may sit inside prose. Refused
when there is no JSON object, the mode differs, the title or prompt is blank, or no rubric point is
left after trimming. The caller then uses [`fallback_task`].

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
