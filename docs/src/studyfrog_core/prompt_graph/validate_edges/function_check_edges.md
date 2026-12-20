# `check_edges`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/validate_edges.rs:8`
- **Visibility:** `pub(super)`

## Purpose

Every edge names existing nodes and ports of one type, and no input port is fed by two edges.

## Errors

`UnknownNode`, `UnknownPort`, `IncompatiblePorts` or `InputTaken`.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
