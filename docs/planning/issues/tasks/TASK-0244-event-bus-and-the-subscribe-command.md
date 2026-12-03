---
id: TASK-0244
type: task
title: "Event bus and the subscribe command"
status: done
resolution: completed
priority: medium
story: STORY-0130
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m12, ui, app]
estimate: 3
created: 2026-11-08
updated: 2026-11-13
---

# TASK-0244: Event bus and the subscribe command

## Description

Part of STORY-0130.

See the story and ADR 0013.

## Definition of done

- [x] `subscribe [kinds...]` registers the connection on the bus and streams matching events until it closes; tested over in-memory streams, a socket and the binary

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

See the story.

### Dependencies

STORY-0130.
