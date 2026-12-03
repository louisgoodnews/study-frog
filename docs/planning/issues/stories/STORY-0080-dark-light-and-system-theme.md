---
id: STORY-0080
type: story
title: "Dark, light and system theme"
status: done
resolution: completed
priority: medium
epic: EPIC-027
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [08c01e11, 7455dcbf]
pull_requests: []
labels: [m11, ui]
estimate: 8
created: 2026-11-03
updated: 2026-11-13
---

# STORY-0080: Dark, light and system theme

## User story

The palettes for both themes exist in `theme.rs`, but the user cannot choose and the screens were only looked at in dark.

## Acceptance criteria

- [x] A setting chooses Dark, Light or Follow system, takes effect at once and is remembered
- [x] Every screen, dialog, chart and toast reads well in both themes, checked with screenshots
- [x] The palette meets a contrast rule that a test checks

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The owner asked on 2026-11-03 for a dark and a light mode and for UI settings in the application, and for an epic for them.

### Design Notes

Tasks TASK-0221, TASK-0222 and TASK-0226.
