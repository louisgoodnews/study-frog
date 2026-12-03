---
id: STORY-0162
type: story
title: "Managed Local Background Sidecar Process and Supervisor"
status: done
resolution: completed
priority: medium
epic: EPIC-055
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m13, agent]
estimate: 5
created: 2026-11-13
updated: 2026-11-16
---

# STORY-0162: Managed Local Background Sidecar Process and Supervisor

## User story

Implement a managed local background sidecar supervisor in studyfrog-agent that launches llama-server on demand, enforces loopback security, and auto-shuts down when idle.

## Acceptance criteria

- [x] SidecarSupervisor spawns local llama-server process on ephemeral loopback port
- [x] Stdin watchdog pipe and graceful signal termination ensure no orphaned processes
- [x] 5-minute idle timer automatically shuts down sidecar process to reclaim 100% of RAM

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Context

Running local LLMs safely without crashing the desktop app or hoarding system RAM.

### Design Notes

See docs/v0.9.0-roadmap.md.

### Dependencies

EPIC-055
