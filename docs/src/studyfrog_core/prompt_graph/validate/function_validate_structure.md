# `validate_structure`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/validate.rs:29`
- **Visibility:** `pub`

## Purpose

Checks a graph's structure and returns the first fault: ids, then edges, then the cycle check.

## Errors

Returns the first `GraphError` found.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
