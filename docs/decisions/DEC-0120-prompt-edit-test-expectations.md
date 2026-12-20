# DEC-0120: Accept five prompt-edit test rewrites that follow DEC-0115

- **Status:** accepted on the coordinator's adoption of the research recommendation (2026-12-20, on the owner's instruction); the owner may revisit it.
- **Date:** 2026-12-20
- **Decided by:** research agents R1–R12 (Haiku), adopted by the coordinator on the owner's instruction.
- **Items affected:** EPIC-095, DEC-0113, DEC-0114, DEC-0115, commit a50b4867
- **ADR:** none.

## Decision

The five rewrites in `a50b4867` are accepted:
- `move_stores_the_position_in_the_graph`: a move is a graph change and is recorded (DEC-0114, DEC-0115).
- `undo_restores_after_move`: the moved node is index 1 in the fixture.
- `undo_with_nothing_to_undo_changes_nothing`: history is cleared first, so Undo has nothing to undo (DEC-0115).
- `removing_an_unknown_node_changes_nothing` and `select_is_not_a_change`: a refused change records nothing and selecting is not a change, so the check compares history before and after.

No product change follows from these.

## Consequences

The reducer matches DEC-0115 as written. An optional cleanup (building the fixture with `model()` directly) can wait.
