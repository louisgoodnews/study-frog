# `render_prompt_graph`

- **Kind:** function
- **Crate:** `studyfrog-config`
- **Source:** `src/prompt_graph.rs:23`
- **Visibility:** `pub`

## Purpose

Renders a prompt graph as a TOML file with the header comment. Parsing the result gives the same graph back.

## Errors

A `ConfigError` if the TOML writer fails.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
