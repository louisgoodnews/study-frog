---
id: EPIC-012
type: epic
title: "SLM runtime"
status: done
resolution: completed
priority: medium
milestone: MS-006
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m6, slm]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-012: SLM runtime

## Summary

Compare typed answers with the reference, locally.

SLM runtime.

## Acceptance criteria

- [x] Runtime swappable behind `SlmRuntime`
- [x] A semantic model runs offline within the latency budget

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0023. The lexical runtime ships first; the semantic runtime waits for the spike (ADR 0004).

### Dependencies

M4 exit.
