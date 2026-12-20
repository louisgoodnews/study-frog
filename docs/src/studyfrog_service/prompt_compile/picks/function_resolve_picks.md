# `resolve_picks`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/prompt_compile/picks.rs:11`
- **Visibility:** `pub(super)`

## Purpose

The (key, option index) pairs for the picks of the library prompt `id` on node `node`. A key the prompt does not
have, or an option name that the key does not offer, is `GraphError::UnknownOption`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
