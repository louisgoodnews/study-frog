---
id: STORY-0014
type: story
title: "Latency capture"
status: done
resolution: completed
priority: medium
epic: EPIC-007
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m3, rehearsal, store]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0014: Latency capture

## User story

Latency capture.

## Acceptance criteria

- [x] Injected monotonic clock; paused time excluded
- [x] Run events persisted per item in one transaction; crash recovery

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Latency is a core data source for reports (M7).

### Design Notes

Children: TASK-0032, TASK-0033.

### Dependencies

Parent epic EPIC-007.
