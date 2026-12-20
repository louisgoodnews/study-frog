# `check_reachable`

- **Kind:** function
- **Crate:** `studyfrog_core`
- **Source:** `src/prompt_graph/reach.rs:9`
- **Visibility:** `pub`

## Purpose

Checks that the graph has a trigger and that every node is reachable from one. Edges are assumed to name existing
nodes; `validate_structure` checks that before it calls this.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
