# `resolve`

- **Kind:** function
- **Crate:** `studyfrog_speech`
- **Source:** `src/choice.rs:33`
- **Visibility:** `pub`

## Purpose

Picks the model to run. `loads` says whether a model's files are present and load.

The chosen model is used when it loads. Otherwise the fallback is used when it loads and is not the chosen
model. When neither loads, the result is `None` and the caller shows the no-model state.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
