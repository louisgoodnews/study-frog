# `store_image`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/images.rs:45`
- **Visibility:** `pub`

## Purpose

Store picture bytes in the vault's `assets/` folder under a name made from `stem` and the content;
the same bytes reuse the same file. Returns the vault-relative path.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
