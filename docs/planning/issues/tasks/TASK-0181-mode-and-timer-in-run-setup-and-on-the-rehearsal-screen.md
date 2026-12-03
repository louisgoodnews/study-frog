---
id: TASK-0181
type: task
title: "Mode and timer in run setup and on the rehearsal screen"
status: done
resolution: completed
priority: medium
story: STORY-0070
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [30ab4561, 84555c45]
pull_requests: []
labels: [m10, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0181: Mode and timer in run setup and on the rehearsal screen

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the setup control and the timer to the screens.

## Definition of done

- [x] Run setup offers the mode and, for a countdown, presets and a custom time
- [x] The rehearsal screen shows the remaining or elapsed time, warns at one minute and ten seconds in text, and announces it to screen readers
- [x] At zero the review opens, and the accessibility audit passes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The engine task of this story.
