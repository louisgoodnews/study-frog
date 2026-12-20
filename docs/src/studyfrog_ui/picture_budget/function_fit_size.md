# `fit_size`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_budget.rs:25`
- **Visibility:** `pub`

## Purpose

The size a picture of `width` x `height` is decoded to: the same size when both sides fit in
[`MAX_SIDE_TEXELS`], otherwise scaled down with its aspect ratio so the longer side fits. Never larger.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
