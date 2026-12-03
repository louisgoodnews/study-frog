---
id: STORY-0023
type: story
title: "Runtime trait and implementation"
status: done
resolution: completed
priority: medium
epic: EPIC-012
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m6, slm]
estimate: 8
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0023: Runtime trait and implementation

## User story

Runtime trait and implementation.

## Acceptance criteria

- [x] `SlmRuntime` with a lexical implementation and a second one proving swappability
- [x] A semantic (candle) embedder is measured against the latency budget
- [x] Models are found, checked and reported when missing

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

ADR 0004 asks for a measured runtime choice.

### Design Notes

Children: TASK-0049 (done), TASK-0050 and TASK-0051 (blocked on the model download decision).
