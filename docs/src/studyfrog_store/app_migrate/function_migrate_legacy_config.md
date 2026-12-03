# `migrate_legacy_config`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/app_migrate.rs:15`
- **Visibility:** `pub`

## Purpose

Copy every file under `legacy` to the same place under `config` unless one is already there.
Returns the files that were copied. A missing `legacy` directory means nothing to do.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
