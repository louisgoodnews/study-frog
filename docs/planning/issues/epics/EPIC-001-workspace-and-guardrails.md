---
id: EPIC-001
type: epic
title: "Workspace and guardrails"
status: done
resolution: completed
priority: medium
milestone: MS-000
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m0, tooling]
created: 2026-10-30
updated: 2026-11-13
---

# EPIC-001: Workspace and guardrails

## Summary

Constraints are non-negotiable and must be machine-checked where possible.

Compilable workspace and automated guardrails enforcing the engineering constraints.

## Acceptance criteria

- [x] `cargo check --workspace` passes
- [x] `scripts/check.sh` enforces fmt, clippy, tests, size, layering, no-OOP

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Children: STORY-0001, STORY-0002.

### Dependencies

None; first epic.
