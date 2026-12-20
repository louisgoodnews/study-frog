# `connect`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/prompt_graph/edit.rs:21`
- **Visibility:** `pub`

## Purpose

Adds an edge if it is valid: its ports must exist and have one type (`check_edge`), its input must be free, and it must
not close a loop. A refused edge leaves the graph as it was.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
