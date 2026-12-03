# `assign_formats`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/format_compare.rs:79`
- **Visibility:** `pub`

## Purpose

Assign a format to each item, counterbalanced and seeded.

Items are taken in uid order (so the input order does not matter) and split into blocks of `formats.len()`.
Each full block gets every format exactly once, in a permutation drawn from `seed`. The last, partial block
gets the first formats of its own permutation. So over the whole deck no format is more than one item ahead
of another, and the same seed and item set always give the same assignment.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
