---
id: TASK-0085
type: task
title: "Slow reads suggest difficulty"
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
commits: [aebcb0b4]
pull_requests: []
labels: [m6, rehearsal, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0085: Slow reads suggest difficulty

## Description

A slow read means struggle even when the answer came in the end.

Slow reads suggest difficulty.

## Definition of done

- [x] Reading over 200 % of the expected time suggests a harder rating: Good to Hard, Easy to Good
- [x] Again and Hard are never softened; short texts are ignored
- [x] The review explains the suggestion

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Reason::Slow in `rehearsal::reading`, property-tested with the fast rules: a slow suggestion is always harder than the given rating.

### Dependencies

TASK-0082.
