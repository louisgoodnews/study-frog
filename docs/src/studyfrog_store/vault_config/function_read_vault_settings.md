# `read_vault_settings`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/vault_config.rs:14`
- **Visibility:** `pub`

## Purpose

The vault settings. A missing file means the defaults; an unreadable or invalid one is an error
naming the file (callers may fall back to the defaults and show the message).

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
