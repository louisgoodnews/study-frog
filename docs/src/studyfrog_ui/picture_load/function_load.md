# `load`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/picture_load.rs:55`
- **Visibility:** `pub`

## Purpose

The picture at `file` under `uri` as this frame shows it. Finished decodes are uploaded first; then the
cache decides: a texture or a miss is shown as it is, and a picture that is neither is queued on the worker.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
