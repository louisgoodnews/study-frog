---
id: TASK-0083
type: task
title: "Post-run review and applying a suggestion"
status: done
resolution: completed
priority: medium
story: STORY-0035
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [32143c91]
pull_requests: []
labels: [m6, ui, service]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0083: Post-run review and applying a suggestion

## Description

Suggestions are only useful if the user can act on them.

Post-run review and applying a suggestion.

## Definition of done

- [x] The review lists previous rating, own mark, own rating and suggested rating with the reason and the reading time
- [x] Applying replaces the rating of the item's latest review and rebuilds its schedule, giving the state the other rating would have produced
- [x] Practice-only runs show suggestions but offer no change; a changed history is refused

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`service::rerate` (replay of the review history; FSRS and SM-2), `ui::review`, `view/summary`. The run log keeps what the user pressed; only the review and the schedule change. The change is one click per item, never automatic.

### Dependencies

TASK-0081, TASK-0082.
