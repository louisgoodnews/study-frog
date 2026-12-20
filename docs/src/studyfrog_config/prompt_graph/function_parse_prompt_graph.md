# `parse_prompt_graph`

- **Kind:** function
- **Crate:** `studyfrog-config`
- **Source:** `src/prompt_graph.rs:17`
- **Visibility:** `pub`

## Purpose

Parses a prompt graph file. Unknown keys, unknown node kinds and nodes without exactly one source are errors.

## Errors

A `ConfigError`, with a line number for TOML syntax errors and none for semantic ones.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
