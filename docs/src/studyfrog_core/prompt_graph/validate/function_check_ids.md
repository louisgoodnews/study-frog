# `check_ids`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/validate.rs:95`
- **Visibility:** private

## Purpose

Every node has a non-empty id, and no id appears on two nodes.

## Errors

`EmptyId` or `DuplicateId`.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
