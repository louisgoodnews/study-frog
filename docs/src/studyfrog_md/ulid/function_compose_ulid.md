# `compose_ulid`

- **Kind:** function
- **Crate:** `studyfrog_md`
- **Source:** `src/ulid.rs:38`
- **Visibility:** `pub`

## Purpose

A ULID from a millisecond timestamp (the low 48 bits are used) and 80 random bits. Ids made
later sort later; the caller supplies both inputs so this stays pure.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
