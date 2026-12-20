# `PromptGraph`

- **Kind:** struct
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph.rs:14`
- **Visibility:** `pub`

## Purpose

A prompt as a graph: its name, its nodes and the edges between their ports. Pure data; checks live in the child modules.

## Parameters or fields

- `name`: the name the prompt is saved under.
- `nodes`: the nodes, each referred to by a unique id.
- `edges`: links from an output port of one node to an input port of another.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
