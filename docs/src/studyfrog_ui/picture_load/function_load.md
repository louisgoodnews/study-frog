# `load`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_load.rs:49`
- **Visibility:** `pub`

## Purpose

The texture of the picture at `file`, drawn under `uri`: from the cache when it is held, otherwise
decoded and uploaded. The decoded copy is moved into the upload and dropped there, so only the GPU
texture stays. `None` when the picture cannot be shown.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
