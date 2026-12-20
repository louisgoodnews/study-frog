# `remove_node`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/prompt_graph/edit.rs:43`
- **Visibility:** `pub`

## Purpose

Removes the node with this id and every edge that touches it. Returns false, and changes nothing, when no node has
the id. The graph may lose its last trigger; saving it as a draft is still allowed.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
