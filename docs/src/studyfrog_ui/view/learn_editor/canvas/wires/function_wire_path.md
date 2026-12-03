# `wire_path`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/learn_editor/canvas/wires.rs:64`
- **Visibility:** `pub`

## Purpose

The points a wire is drawn through, from its start to its arrow's tip. A wire that goes back to a step on the left
runs as an arc above the boxes, so it does not run through the steps between them. A wire from a step to itself
is a loop that rises from the top of the step and comes back down onto it, so it does not hide behind the box.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
