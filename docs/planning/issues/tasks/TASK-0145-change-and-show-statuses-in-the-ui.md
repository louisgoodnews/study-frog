---
id: TASK-0145
type: task
title: "Change and show statuses in the UI"
status: done
resolution: completed
priority: medium
story: STORY-0061
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [c625ce19]
pull_requests: []
labels: [m10, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0145: Change and show statuses in the UI

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the chip, the menu and the roll-up, with labels from the spec.

## Definition of done

- [x] A status chip on the item page changes the status from a menu
- [x] Lists and cards show the status with its label
- [x] A stack shows how many of its items are in each status

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The item page has a drop-down menu "Item status" (Automatic and the five statuses) beside priority and difficulty; saving writes the `status` key only when it changed, so an unknown word in a file stays until the user picks a status. List rows show the status label. A stack's roll-up (`status_counts` in the store, `Effect::LoadStatusCounts`) counts its items and those of its sub-stacks by the effective status. Changing a status from a list and on a stack's Board tab comes with the library (STORY-0057) and the stack overview (STORY-0064). Not seen in a real window; tested headless with the accessibility audit.

### Dependencies

The data model task of this story.
