---
id: STORY-0048
type: story
title: "Reports explorer"
status: done
resolution: completed
priority: medium
epic: EPIC-021
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [e0394d43]
pull_requests: []
labels: [m8, ui]
estimate: 8
created: 2026-10-30
updated: 2026-11-13
---

# STORY-0048: Reports explorer

## User story

Reports explorer.

## Acceptance criteria

- [x] A report screen drills down from the vault to stacks to items with the user's performance

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner reviewed the app again and asked for a knowledge workspace: an item page, images, subjects, reports, an AI agent and more.

### Design Notes

service::explore with report::explore for the maths; the Performance tab of the reports screen drills from the vault to stacks to items, by period, with an activity chart and a subject breakdown. Builds on the existing reports.
