---
id: STORY-0002
type: story
title: "Guardrail scripts"
status: done
resolution: completed
priority: medium
epic: EPIC-001
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m0, tooling]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0002: Guardrail scripts

## User story

Guardrail scripts for M0.

## Acceptance criteria

- [x] `scripts/check.sh` runs fmt, clippy, test, line count, layering, impl scan
- [x] Each check demonstrably fails on a violation

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

P1, P6, P8 need enforcement beyond review.

### Design Notes

Children: TASK-0004, TASK-0005, TASK-0006.

### Dependencies

Parent epic EPIC-001.
