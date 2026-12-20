# DEC-0115: Removal and undo in the prompt Builder (EPIC-095)

- **Status:** accepted on the owner's delegation (2026-12-20); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** implementing agent AGT-271, under the owner's standing rule that design choices are delegated. Recorded by the coordinator.
- **Items affected:** EPIC-095 (Builder editing)
- **ADR:** none.

## Decision

1. **Removal:** a removed node takes every edge that touches it. A removed edge goes alone. Both are removed with the Delete key or a button.
2. **No trigger left:** a removal that leaves the graph with no trigger shows a notice, not an error. The graph can still be saved as a draft (DEC-0112).
3. **Undo:** the Builder keeps at most 50 earlier graphs. Undo restores the last one (Undo button or Ctrl+Z). A refused change records nothing. Selecting is not a change.
4. **No redo.** Redo is left out for now.

## Consequences

- Undo restores node positions, because each history entry is a whole graph (DEC-0114).
- Removing a node also clears its selection.
