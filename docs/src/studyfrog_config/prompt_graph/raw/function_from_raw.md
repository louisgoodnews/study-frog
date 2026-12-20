# `from_raw`

- **Kind:** function
- **Crate:** `studyfrog-config`
- **Source:** `src/prompt_graph/raw.rs:54`
- **Visibility:** `pub`

## Purpose

Converts a file as read into the core graph, checking each node's kind and source.

## Errors

`ConfigError` for an unknown kind, or a node without exactly one source.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
