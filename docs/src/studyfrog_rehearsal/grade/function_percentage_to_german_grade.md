# `percentage_to_german_grade`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/grade.rs:37`
- **Visibility:** `pub`

## Purpose

Convert a percentage to a German grade and its word. Below `pass_mark` the result is always 5.0
(not passed), whatever the band; otherwise the fixed bands apply. A pass mark under 50 % passes
the percentages between it and 50 % with 4.0 (Ausreichend), so the grade never contradicts the mark.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
