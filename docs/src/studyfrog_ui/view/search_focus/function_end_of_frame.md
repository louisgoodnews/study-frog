# `end_of_frame`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/search_focus.rs:118`
- **Visibility:** `pub`

## Purpose

Called once per frame after the views are drawn. A request, or the shortcut, that no search field
took goes to the top-bar field. A field named as focused that is not drawn with the keyboard any
more is cleared from the state (so `state` never names a field that has left the screen).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
