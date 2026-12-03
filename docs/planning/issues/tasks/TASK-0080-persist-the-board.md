---
id: TASK-0080
type: task
title: "Persist the board"
status: done
resolution: completed
priority: medium
story: STORY-0021
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a837d4d1]
pull_requests: []
labels: [m5, store, service]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0080: Persist the board

## Description

ADR 0003: board data is authoritative in SQLite.

Persist the board.

## Definition of done

- [x] Schema v4 stores columns and cards with their order
- [x] Save and load round-trip exactly; one transaction per change
- [x] Service use cases apply a pure board operation and store the result

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Schema v4 `board_column` + `board_card` (cascade); `store::board_store::{save_board, load_board}` replace the whole board in one transaction; service `kanban::apply_board_op` loads (creating the default board once), applies a `BoardOp`, stores, and turns refusals into readable messages. Restart round-trip tested.

### Dependencies

TASK-0046.
