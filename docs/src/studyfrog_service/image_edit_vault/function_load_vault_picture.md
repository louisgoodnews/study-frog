# `load_vault_picture`

- **Kind:** function
- **Crate:** `studyfrog_service`
- **Source:** `src/image_edit_vault.rs:34`
- **Visibility:** private

## Purpose

Validates `rel` as a vault-relative `assets/` picture path, reads its bytes, and returns
`(bytes, lowercase_ext, cleaned_stem)`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
