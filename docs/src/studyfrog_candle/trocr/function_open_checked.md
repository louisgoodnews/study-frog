# `open_checked`

- **Kind:** function
- **Crate:** `studyfrog_candle`
- **Source:** `src/trocr.rs:59`
- **Visibility:** private

## Purpose

The steps of [`trocr_open`] in order: the layout, then the one checked read of the weights, then the model built
from those bytes. Refused before any weights are read when no folder is configured or no hash is approved.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
