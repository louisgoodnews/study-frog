# DEC-0113: How the prompt Builder edits a graph (EPIC-095 slice 4)

- **Status:** accepted on the owner's delegation (2026-12-20); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** AGT-270, the slice 4 build agent, within the brief of EPIC-095 slice 4.
- **Items affected:** EPIC-095 (slice 4), DEC-0110 (Q6), DEC-0106 (Q1 port rules, which are unchanged).
- **ADR:** none. The choices stay inside the UI and the core graph functions; no crate is added.

## Decision

- **Positions are view state.** `PromptGraph` has no position field, and adding one would change the TOML format of slice 1.
  Moved nodes are kept in `EditView.spots` by node id, in whole world units. The layout still places every node not moved.
- **The reducer is pure and lives in `studyfrog-ui` `prompt_edit`.** `reduce(Model, EditMsg) -> Model` holds the graph and the
  view state; `update(State, EditMsg)` is the only function that touches `State`. The graph edits (`add_node`, `connect`) are in
  `studyfrog-core` `prompt_graph::edit`, next to `check_edge`.
- **Every new edge goes through `check_edge`, then an input-free check and a cycle check.** A refused edge changes nothing and
  is kept as the error until the next change.
- **The "Blank" node is a node whose content is own text.** The palette offers four kinds, each with a content choice (a
  library prompt or own text); a condition takes its file type instead.
- **Only an output port starts a connection.** Undo, removal of nodes and edges, and saving stay out of this slice.

## Consequences

- The TOML format and `studyfrog-config` are unchanged.
- A moved position is not saved: it is lost when the graph is loaded again. Saving the layout would be a later decision.
- Slice 6 can save the graph without a position field, and the Builder's `EditView` resets when a new graph is loaded.
