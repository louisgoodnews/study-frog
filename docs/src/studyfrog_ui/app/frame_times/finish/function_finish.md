# `finish`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/app/frame_times.rs:126`
- **Visibility:** `pub`

## Purpose

Write the CSV to the recorder's path and log the summary. A failed write is logged, not returned:
the window is closing and has nowhere to report it. The file is written even when no frame was drawn
(it then holds the header only).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
