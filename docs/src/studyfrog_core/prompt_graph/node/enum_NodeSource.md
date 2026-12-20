# `NodeSource`

- **Kind:** enum
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/node.rs:19`
- **Visibility:** `pub`

## Purpose

What a node holds: a prompt-library entry with the user's picks, the text the user typed in a blank node, or the file type a condition tests.

## Parameters or fields

- `Library { id, picks }`: a library prompt id, its file name without `.md`, and the changed choices as parameter key to option name.
- `Rule(SourceRule)`: the file type a condition tests (EPIC-095 Q5). Only a condition holds it.
- `Blank(String)`: user text, kept as written; Markdown formatting is applied on save (a later slice).

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
