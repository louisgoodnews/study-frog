# `edge_pairs`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/cycle.rs:37`
- **Visibility:** private

## Purpose

Turns the edges into pairs of node indices. An edge that names an unknown node is left out, since `validate` reports it.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
