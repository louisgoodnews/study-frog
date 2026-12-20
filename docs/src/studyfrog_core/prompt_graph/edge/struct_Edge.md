# `Edge`

- **Kind:** struct
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/edge.rs:5`
- **Visibility:** `pub`

## Purpose

A link from an output port of one node to an input port of another. The port indices are checked by `validate`.

## Parameters or fields

- `from`, `to`: node ids.
- `from_port`, `to_port`: port indices, as listed by `ports_of`.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
