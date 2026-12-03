---
id: TASK-0294
type: task
title: "Assignments panel, group collaboration drawer, turn-in form, and grade view"
status: done
resolution: completed
priority: medium
story: STORY-0211
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f0cbee95, e3d5faba, 810adaaa]
pull_requests: []
labels: [m14, ui]
estimate: 3
created: 2026-11-23
updated: 2026-11-24
---

# TASK-0294: Assignments panel, group collaboration drawer, turn-in form, and grade view

## Description

Part of `STORY-0211`. Users need a clear workspace beside the lecture chat to view assigned tasks, collaborate with simulated groupmates, submit answers, and inspect teacher grades.

Build the assignment and grading UI components inside the Classroom screen (`studyfrog-ui`):
- Assignment cards showing solo vs group badge, participants, and status.
- Task detail drawer with group collaboration thread (for group tasks), answer editor, and confirmed Turn In button.
- Graded result view showing score, per-criterion feedback, and teacher comments.

## Definition of done

- [x] An assignments panel lists active and completed solo and group tasks with status badges (`assigned`, `submitted`, `graded`) and assignee/group rosters
- [x] For group tasks, users can exchange messages with simulated groupmates and draft the shared submission before clicking Turn in
- [x] Graded tasks display the teacher's score, grade, rubric breakdown, and narrative feedback clearly in the UI

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

- Ensure all buttons and inputs have clear accessible labels so `ui tree` and keyboard navigation work cleanly.

### Dependencies

- `STORY-0211`, `TASK-0292`, `TASK-0293`
