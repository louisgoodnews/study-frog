# `walk`

- **Kind:** function
- **Crate:** `studyfrog_rehearsal`
- **Source:** `src/learn_interp.rs:43`
- **Visibility:** `pub`

## Purpose

Walk from `from` (the start node, or the rate node the item is waiting at) with a rating word
(`again`, `hard`, `good`, `easy`). `counts` holds how many times each node has been entered for this
item, and is updated; a node that would exceed `cap` ends the walk.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
