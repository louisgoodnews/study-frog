---
id: TASK-0154
type: task
title: "Goals tab"
status: done
resolution: completed
priority: medium
story: STORY-0064
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [d70e53f5]
pull_requests: []
labels: [m10, ui, md]
estimate: 2
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0154: Goals tab

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the Goals section to the stack file and an editor on the tab.

## Definition of done

- [x] The tab shows the stack's goals as a bullet list that the user edits in place at any time, with check boxes allowed
- [x] Goals are stored under a Goals heading in the stack's Markdown file and survive a round trip, a restart and a backup

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

STORY-0063.
