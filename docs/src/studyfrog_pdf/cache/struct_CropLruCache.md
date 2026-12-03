# `CropLruCache`

- **Kind:** struct
- **Crate:** `studyfrog_pdf`
- **Source:** `src/cache.rs:44`
- **Visibility:** `pub`

## Purpose

Bounded LRU cache of rasterized PDF crops.

Front of `entries` is the most recently used (MRU) item; back is least recently used (LRU).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
