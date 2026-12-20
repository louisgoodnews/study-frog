# `read_verified`

- **Kind:** function
- **Crate:** `studyfrog_candle`
- **Source:** `src/trocr/verify.rs:17`
- **Visibility:** `pub`

## Purpose

Reads the weights and checks them against `approved` (hex, either case). The hash is computed only when the record
does not prove the file unchanged; the flag in the result says whether it was. A match stores a new record. A
mismatch refuses with `ModelNotApproved` and clears the record.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
