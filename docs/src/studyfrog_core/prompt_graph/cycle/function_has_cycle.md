# `has_cycle`

- **Kind:** function
- **Crate:** `studyfrog-core`
- **Source:** `src/prompt_graph/cycle.rs:7`
- **Visibility:** `pub`

## Purpose

Reports whether the edges form a loop. A prompt runs once from its trigger, so a loop has no meaning. Uses Kahn's algorithm, which needs no crate.

## Returns

`true` when some nodes cannot be removed by repeatedly taking nodes with no incoming edges. A self-loop counts.

## Notes

Part of the EPIC-095 slice that adds the prompt graph model and its file format. See the epic notes for what follows.
