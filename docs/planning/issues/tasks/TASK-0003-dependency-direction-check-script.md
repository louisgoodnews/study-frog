---
id: TASK-0003
type: task
title: "Dependency-direction check script"
status: done
resolution: completed
priority: medium
story: STORY-0001
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m0, tooling]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0003: Dependency-direction check script

## Description

Part of STORY-0001.

Dependency-direction check script.

## Definition of done

- [x] `scripts/check-deps.sh` fails on a forbidden edge (demonstrated core->ui)
- [x] Allowed edges match ADR 0001

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Allowed-edge table is in the script; update it together with ADR 0001.

### Dependencies

Parent story STORY-0001.

### Open Questions

Using `cargo metadata` instead of manifest parsing would also catch renamed deps.
