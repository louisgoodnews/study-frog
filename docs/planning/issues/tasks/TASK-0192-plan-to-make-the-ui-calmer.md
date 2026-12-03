---
id: TASK-0192
type: task
title: "Plan to make the UI calmer"
status: done
resolution: completed
priority: medium
story: STORY-0072
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [49ed8a15, 7a1fa049]
pull_requests: []
labels: [m10, ui, docs, decision]
estimate: 3
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0192: Plan to make the UI calmer

## Description

The owner tested 0.3.0 for a short while on 2026-11-03 and sent five screenshots with a list of observations: missing padding, a crowded Create dialog header, no confirmation when cancelling a filled dialog, no import suggestions, hard-to-read window buttons, no in-app exit button, a cramped streak and an overall dense UI.

The owner finds the UI convoluted and cramped: one searches for information while being flooded with it. Write down a plan before changing screens.

## Definition of done

- [x] A short spec in docs/specs lists where the UI shows too much at once and what to cut, move or group, with the screenshots as the reference
- [x] The owner has accepted it

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The plan is in `docs/specs/ui-calm.md`; the owner said on 2026-11-03 that the library, the dashboard, the rehearsal setup, the settings and help are affected most, then the whole application. The first part is built (see the spec) and the owner accepted it on 2026-11-03 ("looks far better"); the remaining screens are TASK-0195. Ideas to put to the owner: more space between groups, fewer controls per row, a quieter sidebar, collapsible side lists, and progressive disclosure on the stack and Home pages.

### Open Questions

Which screens bother the owner most?
