# `Level`

- **Kind:** enum
- **Crate:** `studyfrog_log`
- **Source:** `src/severity.rs:7`
- **Visibility:** `pub`

## Purpose

How severe a record is. `Error` is the most severe, so a record is enabled when its level is
less than or equal to the minimum level: `record_level <= minimum`.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
