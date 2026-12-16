# `search`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/help/find.rs:75`
- **Visibility:** `pub`

## Purpose

The pages whose title or text contains `query` (case does not matter): title matches first, then the
rest, supplied before user pages within each, at most [`MAX_HITS`].

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
