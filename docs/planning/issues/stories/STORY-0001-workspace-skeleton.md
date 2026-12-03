---
id: STORY-0001
type: story
title: "Workspace skeleton"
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
labels: [m0, core, tooling]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0001: Workspace skeleton

## User story

Workspace skeleton for M0.

## Acceptance criteria

- [x] 12 crates exist under `crates/` with lib.rs doc comments
- [x] App depends only on ui; no domain crate depends on ui or app
- [x] Dependency direction is machine-checked

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Layout from ADR 0001.

### Design Notes

Children: TASK-0001, TASK-0002, TASK-0003.

### Dependencies

Parent epic EPIC-001.
