# `fit_start`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/app/viewport.rs:53`
- **Visibility:** `pub(super)`

## Purpose

Keeps a window started with `--size` at the size asked for. A desktop may maximise a new window whose asked size is
at or above its work area, so the window opens at another size; the screenshot path does the same
(`app_shot/window.rs`), and this is the path of a plain start.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
