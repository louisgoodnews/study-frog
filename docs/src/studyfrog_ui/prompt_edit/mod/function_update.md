# `update`

- **Kind:** function
- **Crate:** `studyfrog_ui`
- **Source:** `src/prompt_edit/mod.rs:18`
- **Visibility:** `pub`

## Purpose

Applies one editing message to the graph of the run section and to the view state. Nothing happens without a graph.
A change to the graph drops the message prepared from the old graph, so Send cannot send a stale graph.

## Notes

Written from the `///` comment by `scripts/source/pages.py`. Add parameters, returns,
errors and an example from [item-doc.md](/docs/templates/item-doc.md) as the item needs them.
