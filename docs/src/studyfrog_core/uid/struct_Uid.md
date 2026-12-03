# `Uid`

- **Kind:** struct
- **Crate:** `studyfrog_core`
- **Source:** `src/uid.rs:6`
- **Visibility:** `pub`

## Purpose

Stable, persisted identity of a stack or item: the 128 bits of the ULID stored in
front-matter. Parsing and formatting live in `studyfrog-md`; this crate only carries the bits.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
