# `texture_id`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/pdf_texture.rs:12`
- **Visibility:** private

## Purpose

Keyed by the pixels, not the requested scale: a fallback picture of another size (a thumbnail
shown while the sharp render is in flight) then gets its own handle and never takes over the
handle of the sharp picture.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
