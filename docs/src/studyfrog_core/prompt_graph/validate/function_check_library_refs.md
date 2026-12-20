# `check_library_refs`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/validate.rs:80`
- **Visibility:** `pub`

## Purpose

Checks that every library node names a prompt that the caller's `known` lookup accepts. The lookup is passed in so this crate does not depend on the service that holds the library.

## Errors

`GraphError::UnknownLibraryPrompt` with the first missing id.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
