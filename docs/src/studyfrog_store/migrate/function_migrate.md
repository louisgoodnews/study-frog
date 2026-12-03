# `migrate`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/migrate.rs:34`
- **Visibility:** `pub`

## Purpose

Bring the database up to the last migration; returns the resulting version.
A database newer than `migrations` is refused untouched.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
