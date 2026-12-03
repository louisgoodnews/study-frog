---
id: TASK-0174
type: task
title: "Self-assessment against measured results"
status: done
resolution: completed
priority: medium
story: STORY-0068
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [m11, report, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0174: Self-assessment against measured results

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add the data functions and the report view.

## Definition of done

- [x] A report shows self-rated performance next to accuracy and familiarity over time and says how many entries it uses
- [x] A test on a simulated history shows the calibration measure is computed correctly

## Resolution

Completed before the move to `docs/planning/`. No commit footer names this item.

## Notes

### Dependencies

The data model task of this story and STORY-0058.
