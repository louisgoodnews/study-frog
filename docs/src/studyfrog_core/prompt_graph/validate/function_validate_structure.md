# `validate_structure`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/validate.rs:68`
- **Visibility:** `pub`

## Purpose

Checks a graph's structure and returns the first fault: ids, the source of each kind, edges, the cycle check, then reachability from a trigger.

## Errors

Returns the first `GraphError` found.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
