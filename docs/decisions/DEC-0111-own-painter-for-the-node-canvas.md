# DEC-0111: Use our own painter for the node canvas (EPIC-095 R1)

- **Status:** accepted on the owner's delegation (2026-12-20). Confirms DEC-0106 R1.
- **Date:** 2026-12-20
- **Decided by:** research agent AGT-265, on the owner's standing rule that research decides questions the owner lacks expertise for. Recorded by the coordinator.
- **Items affected:** EPIC-095 (slice 3 canvas, slice 4 reducer)
- **Research:** `RESEARCH-epic-095-canvas.md` (draft in the AGT-265 worktree).
- **ADR:** none.

## Decision

The node canvas is our own painter on egui 0.37, reusing the existing FrogCanvas primitives (pan, zoom, drag, quadtree, edge and node paint). No node-graph crate is added.

## Reasons

- egui-snarl 0.13.0 is the only maintained candidate that targets egui 0.37. It keeps its own node and wire store, which conflicts with the pure `update(State, Msg)` reducer and the `check_edge` gate.
- egui_node_graph2 0.7.0 pins egui 0.29, so it cannot be used. The egui_node_graph 0.1 to 0.4 releases are yanked. egui_graphs 0.33 targets egui 0.38.
- The existing canvas already covers most of what the editor needs.

## Open note for the owner

- The brief cites a "1 MB binary budget". No such budget is in `docs/`. The only binary figures are 19.8 MB without the script fonts and 36.7 MB with all five (TASK-0374, TASK-0386). Say whether a size limit applies to the binary.
- Not verified: the licences of egui_node_graph2, egui_node_editor and egui_graphs. Binary size was not measured (no builds).
