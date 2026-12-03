---
id: TASK-0272
type: task
title: "Five-minute idle auto-shutdown and memory reclamation supervisor"
status: done
resolution: completed
priority: medium
story: STORY-0162
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, agent]
estimate: 3
created: 2026-11-13
updated: 2026-11-16
---

# TASK-0272: Five-minute idle auto-shutdown and memory reclamation supervisor

## Description

Part of STORY-0162.

See STORY-0162 and docs/v0.9.0-roadmap.md.

## Definition of done

- [x] Add inactivity timer to SidecarSupervisor stopping child process after 5 minutes of idle time to free all memory

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

STORY-0162
