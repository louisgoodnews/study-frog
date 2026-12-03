---
id: TASK-0095
type: task
title: "Notification list"
status: done
resolution: completed
priority: medium
story: STORY-0036
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [dbbf685e]
pull_requests: []
labels: [m8, ui]
estimate: 2
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0095: Notification list

## Description

Notification list.

## Definition of done

- [x] Every new status notice is also kept in a list (last 30) shown by the bell, with a badge for the unseen ones

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`chrome::track_notice` runs after every update; opening the bell marks them seen.

### Dependencies

TASK-0093.
