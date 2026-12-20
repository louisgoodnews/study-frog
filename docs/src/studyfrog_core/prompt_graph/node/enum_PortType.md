# `PortType`

- **Kind:** enum
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/node.rs:28`
- **Visibility:** `pub`

## Purpose

The type of a port. An edge may join two ports only when their types are equal, so a text port cannot feed a source port.

## Parameters or fields

- `Source`: the material the prompt works on.
- `Text`: prompt text produced by a step.

The type rules are provisional until the owner confirms them (see EPIC-095 notes).

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
