# `fit_aspect`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit/geometry.rs:60`
- **Visibility:** private

## Purpose

Computes target dimensions `(w, h)` that fit `(sw, sh)` inside `(max_w, max_h)` while keeping aspect ratio,
clamped to at least `1x1`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
