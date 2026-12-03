# `load_link_graph`

- **Kind:** function
- **Crate:** `studyfrog_store`
- **Source:** `src/link_graph.rs:32`
- **Visibility:** `pub`

## Purpose

Build the link graph from the index. A link resolves to the items whose title equals its target
(ignoring case); links that resolve to nothing are left out.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
