# `V19`

- **Kind:** const
- **Crate:** `studyfrog_store`
- **Source:** `src/schema_later/v15_to_v19.rs:37`
- **Visibility:** `pub(crate)`

## Purpose

The run order `least_familiar` and the familiarity bound of the filter. A CHECK cannot be changed in place,
so the `run` table (which no other table refers to) is rebuilt with its rows.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
