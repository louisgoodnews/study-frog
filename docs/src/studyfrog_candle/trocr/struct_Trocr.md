# `Trocr`

- **Kind:** struct
- **Crate:** `studyfrog_candle`
- **Source:** `src/trocr.rs:22`
- **Visibility:** `pub`

## Purpose

A loaded TrOCR model. Decoding needs the model mutably (its key-value cache), so it sits behind a lock.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
