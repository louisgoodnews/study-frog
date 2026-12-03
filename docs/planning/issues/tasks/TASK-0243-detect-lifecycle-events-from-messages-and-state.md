---
id: TASK-0243
type: task
title: "Detect lifecycle events from messages and state"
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
labels: [m12, ui]
estimate: 3
created: 2026-11-08
updated: 2026-11-13
---

# TASK-0243: Detect lifecycle events from messages and state

## Description

Part of STORY-0130.

See the story and ADR 0013.

## Definition of done

- [x] vault_opened, vault_closed, item_created, item_saved and rehearsal_finished are derived from the applied messages and a before/after probe of the state; unit tests

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

See the story.

### Dependencies

STORY-0130.
