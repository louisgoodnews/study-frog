# `presented_format`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/format_compare.rs:51`
- **Visibility:** `pub`

## Purpose

The format an item is presented in, given the format it was assigned and whether its text has cloze gaps.
`None` when a run cannot present that format for the item: match is a round of its own, and a cloze needs gaps.
Such an item is not logged in the comparison.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
