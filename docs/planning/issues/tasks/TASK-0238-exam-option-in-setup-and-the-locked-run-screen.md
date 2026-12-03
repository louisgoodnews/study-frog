---
id: TASK-0238
type: task
title: "Exam option in the setup and the locked run screen"
status: done
resolution: completed
priority: medium
story: STORY-0128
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

# TASK-0238: Exam option in the setup and the locked run screen

## Description

Part of STORY-0128.

`view/setup_how.rs`, `view/run.rs`, `view/run_card.rs`, `run_update.rs`.

## Definition of done

- [x] Exam is selectable in the setup with its explanation, and the run screen offers only the answer field and Submit (disabled while blank) without skip, show-answer, marks or ratings; tested in the harness

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Design Notes

Esc does not stop an exam; only the Stop button does, and a stopped exam is not graded.

### Dependencies

TASK-0237.
