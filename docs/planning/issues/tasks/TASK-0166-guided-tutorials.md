---
id: TASK-0166
type: task
title: "Guided tutorials"
status: done
resolution: completed
priority: medium
story: STORY-0066
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e795388d, 0f3f7157, f1f2213f, 36c7e87a]
pull_requests: []
labels: [m10, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0166: Guided tutorials

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the tutorial runner as a pure state machine and the screen.

## Definition of done

- [x] A first-run tutorial offers a stack, a card, a rehearsal and the calendar, and can be skipped and repeated
- [x] Each tutorial step opens the screen it describes and is done when the user has done it

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`studyfrog-ui/src/tutorial.rs`: a step is done when a count read from the state grew since the step began (stacks, items, ratings in the run, planned sessions once the calendar is read). The offer is remembered as `tutorial_offered` in `app.toml`.

### Dependencies

The viewer task of this story.
