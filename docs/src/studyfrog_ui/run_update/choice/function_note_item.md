# `note_item`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/run_update/choice.rs:33`
- **Visibility:** `pub(crate)`

## Purpose

A loaded item's choice block, when it is a choice item in an answer or an exam run. The front matter's
`answer_type` must agree with the option markers in the body; a disagreement is logged and the
item is answered as typed text instead.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
