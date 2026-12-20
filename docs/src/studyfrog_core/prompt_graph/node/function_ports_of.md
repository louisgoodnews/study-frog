# `ports_of`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/node.rs:57`
- **Visibility:** `pub`

## Purpose

The ports a kind of node offers: a trigger has one source output, an action turns a source into text, a condition routes a source to one of two outputs, and a task turns text into text.

## Returns

A `PortSpec` with static slices, so the call allocates nothing.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
