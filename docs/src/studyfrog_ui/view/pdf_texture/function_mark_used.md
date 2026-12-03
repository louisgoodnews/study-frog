# `mark_used`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/view/pdf_texture.rs:41`
- **Visibility:** `pub`

## Purpose

After drawing the picture of `key`: mark it as used again when it has fallen into the older
half of the cache, so the least recently used pictures are the ones let go.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
