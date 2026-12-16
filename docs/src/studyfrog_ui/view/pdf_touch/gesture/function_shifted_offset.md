# `shifted_offset`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/pdf_touch/gesture.rs:53`
- **Visibility:** `pub`

## Purpose

The scroll offset that keeps the content point under `anchor` in place when the content is
scaled by `ratio` (new size over old size), then moved by the fingers' `translation`.

The content point under the anchor is `offset + anchor`; after scaling it is `(offset +
anchor) * ratio`, so the new offset is that minus the anchor, minus the translation.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
