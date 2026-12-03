---
id: TASK-0073
type: task
title: "Run setup screen (plan picker)"
status: done
resolution: completed
priority: medium
story: STORY-0017
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [6af567b5]
pull_requests: []
labels: [m4, ui, rehearsal]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0073: Run setup screen (plan picker)

## Description

Owner requirement: rehearsal is not only spaced repetition.

Run setup screen (plan picker).

## Definition of done

- [x] Pick order (spaced, in order, shuffled, hardest/easiest first, stalest, lowest recall), filters (kind, stack, tags, state, difficulty), limit, requeue and schedule effect
- [x] Defaults follow the standard plans; a practice-only run is clearly labelled
- [x] Shows how many items match before starting

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`ui/src/setup.rs` (pure): `SetupForm` -> validated `RunPlan` (`plan_from_form`, explains bad limits/difficulty), presets with the documented defaults, `apply_edit`, and the update that asks for a fresh count after every edit. The count comes from `studyfrog_service::queue::preview_queue`, which now builds queues from the index (`load_indexed_items`), not from parsed files. Practice-only is labelled on screen. The "Start rehearsal" button arrives with TASK-0039. The day used for daily limits is the UTC day (a local-midnight setting needs a time-zone source; flagged).

### Dependencies

TASK-0037.

### Open Questions

Saved presets? Defer.
