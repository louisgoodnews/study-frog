---
id: EPIC-003
type: epic
title: "Core domain types"
status: done
resolution: completed
priority: medium
milestone: MS-001
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m1, core]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-003: Core domain types

## Summary

Domain data model is the root of the dependency graph and must be stable before storage and UI.

Data-only domain types for the whole product.

## Acceptance criteria

- [x] `studyfrog-core` defines ids, arenas, Stack, Note, Card, Question, Review, Run and event types as data only
- [x] No inherent impl blocks (repo-lint passes)

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0005, STORY-0006. SoA/arena layouts per P3.

### Dependencies

M0 exit.

### Open Questions

Which fields of Run/Event are hot enough for SoA (decide with the M3 benchmark)?
