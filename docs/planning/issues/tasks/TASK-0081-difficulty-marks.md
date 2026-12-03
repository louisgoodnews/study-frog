---
id: TASK-0081
type: task
title: "Difficulty marks during a run"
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
labels: [m6, rehearsal, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0081: Difficulty marks during a run

## Description

Marks are separate from the Again/Hard/Good/Easy rating: they are how the item felt.

Difficulty marks during a run.

## Definition of done

- [x] `Action::Mark(Easy|Medium|Difficult)` is valid while an item is on screen, before or after the reveal
- [x] The mark is an `ItemMarked` event, stored and loaded with the run; the last mark counts
- [x] Buttons and the keys E, M and D send it; the chosen mark is highlighted

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

They do not change the schedule or the rating. Aggregating marks into a per-item difficulty is left for reporting (M7).
