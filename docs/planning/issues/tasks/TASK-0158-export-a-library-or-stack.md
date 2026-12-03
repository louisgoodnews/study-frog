---
id: TASK-0158
type: task
title: "Export a library or stack"
status: done
resolution: completed
priority: medium
story: STORY-0065
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [d6975e2e]
pull_requests: []
labels: [m10, app, md]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0158: Export a library or stack

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Add pure encoders and the service function that writes them.

## Definition of done

- [x] JSON, CSV and Markdown exports of the library or of one stack, with pictures and PDFs in a zip
- [x] Exporting and importing a JSON file into an empty vault gives the same items, verified by a round-trip test

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Dependencies

The specification task of this story.
