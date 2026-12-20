# `open_approved`

- **Kind:** function
- **Crate:** `studyfrog_candle`
- **Source:** `src/trocr/approved.rs:21`
- **Visibility:** `pub`

## Purpose

Opens the approved model from the models folder `models` as a recogniser. `record` is the verified check the worker keeps for the app session (DEC-0103). Refused, before the weights are read, when its files are missing or no hash is approved; refused after the read when the weights do not match [`SHA256`].

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
