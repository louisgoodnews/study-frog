---
id: TASK-0222
type: task
title: "Choose the theme (dark, light or follow the system)"
status: done
resolution: completed
priority: medium
story: STORY-0080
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

# TASK-0222: Choose the theme (dark, light or follow the system)

## Description

The owner asked on 2026-11-03 for a dark and a light mode and for UI settings in the application, and for an epic for them.

The palettes of both themes exist; the application follows the system without a choice today.

## Definition of done

- [x] A `theme` setting (dark, light or system) is read from and written to app.toml and the first start uses the system's
- [x] The choice is changed in the application (a control in the top bar's profile menu and in Settings) and takes effect at once without restarting
- [x] With 'system' a change of the system's theme while the app runs is followed
- [x] The choice is tested: the visuals in egui's context follow the setting

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`theme::apply` already installs the visuals for both egui themes; add `ThemePreference` to `AppSettings` and call `ctx.set_theme(...)` from an effect or at start-up. Pure state: the setting; the context change in the shell.

Built on 2026-11-03: `theme` (system, dark, light) in `app.toml`; the control is in Settings > Appearance and the profile menu; `theme_apply::sync` applies it every frame a setting changed, so no restart is needed; the first start follows the system. Tested through the egui context (`tests/appearance.rs`).

### Dependencies

TASK-0221.
