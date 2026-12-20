# `RawGraph`

- **Kind:** struct
- **Crate:** `studyfrog-config`
- **Source:** `src/prompt_graph/raw.rs:12`
- **Visibility:** `pub`

## Purpose

The TOML shape of a prompt graph file: `name`, then `[[node]]` and `[[edge]]` tables. Unknown keys are errors.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
