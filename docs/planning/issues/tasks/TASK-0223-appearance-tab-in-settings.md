---
id: TASK-0223
type: task
title: "Appearance tab in Settings"
status: done
resolution: completed
priority: medium
story: STORY-0081
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f1c80787]
pull_requests: []
labels: [m11, ui]
estimate: 3
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0223: Appearance tab in Settings

## Description

The owner asked on 2026-11-03 for a dark and a light mode and for UI settings in the application, and for an epic for them.

Where the user finds the settings.

## Definition of done

- [x] Settings has an Appearance tab with the theme and the other settings of TASK-0221, a sample that shows the changes live and a button that restores the defaults
- [x] Every control has an accessible name and a keyboard route
- [x] The tab is remembered like the others

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Uses the tab bar and the grouped cards of the calmer UI.

Built on 2026-11-03: `view/settings_appearance.rs`: groups for theme, size and density, colours and motion, start-up and window, a live sample and a restore button; accessible names are tested.

### Dependencies

TASK-0221.
