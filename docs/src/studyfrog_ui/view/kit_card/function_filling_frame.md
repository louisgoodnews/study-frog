# `filling_frame`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/kit_card.rs:136`
- **Visibility:** `pub`

## Purpose

A frame as tall as the space left in its column, so a panel fills the height of the window (TASK-0326). The
frame's outer rect is the available height, and `add` lays out the content inside it. The sibling of
`spanning_frame` for the vertical axis: a panel that must fill the row and the column uses both. A column with no
height bound (inside a scroll area) keeps its content's height.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
