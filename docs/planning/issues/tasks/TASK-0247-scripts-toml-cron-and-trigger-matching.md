---
id: TASK-0247
type: task
title: "scripts.toml, cron and trigger matching"
status: done
resolution: completed
priority: medium
story: STORY-0132
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m12, service]
estimate: 3
created: 2026-11-08
updated: 2026-11-13
---

# TASK-0247: scripts.toml, cron and trigger matching

## Description

Part of STORY-0132.

See the story and ADR 0013.

## Definition of done

- [x] Config parsing with per-entry errors, the cron parser and matcher, due jobs per minute and jobs per event; pure, unit tested with an injected clock

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

See the story.

### Dependencies

STORY-0132.
