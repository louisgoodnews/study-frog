# `Node`

- **Kind:** struct
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/node.rs:46`
- **Visibility:** `pub`

## Purpose

A node of a prompt graph: an id unique in its graph, a kind and a source.

## Parameters or fields

- `id`: unique within the graph; edges name nodes by it.
- `kind`: what the node does.
- `source`: the library prompt or the blank text the node holds.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
