# `NodeSource`

- **Kind:** enum
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/node.rs:19`
- **Visibility:** `pub`

## Purpose

What a node holds: the id of a prompt-library entry, or the text the user typed in a blank node.

## Parameters or fields

- `Library(String)`: a library prompt id, its file name without `.md`.
- `Blank(String)`: user text, kept as written; Markdown formatting is applied on save (a later slice).

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
