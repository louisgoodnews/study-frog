---
id: TASK-0142
type: task
title: "Settings tab bar and domain grouping"
status: done
resolution: completed
priority: medium
story: STORY-0060
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [a18ce0ba]
pull_requests: []
labels: [m10, ui]
estimate: 3
created: 2026-11-02
updated: 2026-11-13
---

# TASK-0142: Settings tab bar and domain grouping

## Description

The owner asked on 2026-11-02 for the 0.3.0 release to focus on usability and insight: a fuller notification center, the vault in the bar, a redesigned library and stack view (Jira as the reference), a familiarity score, tabbed settings, item statuses and calendar scheduling that respects them.

Split `view/settings.rs` into one view per tab and add the tab bar.

## Definition of done

- [x] Settings show a tab bar and one tab at a time, each with the settings of its domain
- [x] The last tab is remembered per profile and Left and Right move between tabs
- [x] No setting is lost or duplicated, shown by a test that lists every setting once
- [x] The accessibility audit passes

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The tabs are data: `SettingsTab` and `SHOWN` in `app_settings_ui.rs`, and `sections_of` in `view/settings.rs` maps a tab to its groups of settings. A tab with no settings yet (General, Appearance, Notifications) is not shown, and joins `SHOWN` when its first setting arrives. The last tab is the `settings_tab` key of `app.toml`, which is one file per profile. Left and Right step through the tabs when no text field has focus. Not seen in a real window; tested headless with the accessibility audit.
