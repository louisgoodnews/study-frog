# `trocr_open`

- **Kind:** function
- **Crate:** `studyfrog_candle`
- **Source:** `src/trocr.rs:36`
- **Visibility:** `pub`

## Purpose

Open the model, with the approved hash checked once per app session (DEC-0103). `record` carries the check from an earlier Convert. Any refusal or error clears it, so the next Convert checks again.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
