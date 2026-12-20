# `check_edge`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/validate_edges.rs:25`
- **Visibility:** `pub`

## Purpose

Checks one edge: both ends exist, both port indices are offered by their kinds, and the port types are equal.

## Errors

`UnknownNode`, `UnknownPort` or `IncompatiblePorts`.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
