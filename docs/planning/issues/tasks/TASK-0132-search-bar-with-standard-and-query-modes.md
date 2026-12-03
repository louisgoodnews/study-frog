---
id: TASK-0132
type: task
title: "Search bar with Standard and Query modes"
status: done
resolution: completed
priority: medium
story: STORY-0057
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f32883e9]
pull_requests: []
labels: [m10, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0132: Search bar with Standard and Query modes

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Build the bar on the parser and the list.

## Definition of done

- [x] The bar toggles between filter fields and a query box, each narrowing the list
- [x] Query mode shows errors under the box and completes field names; Standard converts to Query and back
- [x] The accessibility audit passes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The parser and list tasks of this story.
