# `fit_window`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/app_shot/window.rs:13`
- **Visibility:** `pub(super)`

## Purpose

Restore the window to the requested size (`--size`, in points). A desktop may maximise a new window whose
asked size is near the screen's work area, so the picture would show another layout; un-maximising and
setting the size again keeps the picture at the size asked for.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
