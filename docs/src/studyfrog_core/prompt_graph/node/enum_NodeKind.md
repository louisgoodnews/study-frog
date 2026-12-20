# `NodeKind`

- **Kind:** enum
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/node.rs:6`
- **Visibility:** `pub`

## Purpose

The kind of a node in EPIC-095: trigger, action, condition or task. The kind decides the node's ports.

## Parameters or fields

- `Trigger`: starts the prompt with the file or topic the user gives.
- `Action`: asks the model to do something with the source.
- `Condition`: routes the source to one of two branches.
- `Task`: a step with its own output format.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
