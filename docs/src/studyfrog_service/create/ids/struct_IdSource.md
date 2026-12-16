# `IdSource`

- **Kind:** struct
- **Crate:** `studyfrog_service`
- **Source:** `src/create/ids.rs:12`
- **Visibility:** `pub`

## Purpose

The inputs for a fresh id: the current time and 80 random bits. Supplied by the caller so the
use cases stay deterministic; see [`fresh_id_source`].

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
