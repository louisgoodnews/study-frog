# `completions`

- **Kind:** function
- **Crate:** `studyfrog_script`
- **Source:** `src/editor/complete.rs:24`
- **Visibility:** `pub`

## Purpose

The names that complete the word before `cursor`, in a stable order. After `vault.`, the vault's members; otherwise
the keywords, the built-ins and `vault`. Empty when nothing is being typed.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
