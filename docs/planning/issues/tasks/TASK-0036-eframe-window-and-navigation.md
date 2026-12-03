---
id: TASK-0036
type: task
title: "eframe window and navigation"
status: done
resolution: completed
priority: medium
story: STORY-0016
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [f25ed8f1]
pull_requests: []
labels: [m4, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0036: eframe window and navigation

## Description

eframe/egui 0.37 (glow, wayland, x11, accesskit); egui_kittest for headless tests. The vault path is a text field plus a recent-vaults list; a native folder dialog would need `rfd` (portal/GTK weight) and is deferred. The last vault is remembered in `$XDG_CONFIG_HOME/studyfrog/app.toml` (`studyfrog-config` + `studyfrog-store`, written atomically).

eframe window and navigation.

## Definition of done

- [x] Window opens, screen navigation works, vault path chosen and remembered
- [x] Accessibility/IME spike notes recorded in ADR 0002
- [x] studyfrog-app depends only on studyfrog-ui

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

Keep rendering functions free: `fn screen(state:&State, ui:&mut Ui) -> Vec<Msg>`.

### Open Questions

Resolved: yes. Logic and views are tested headlessly with egui_kittest; a real-window smoke test is `studyfrog --smoke-frames N`, which passed locally (see ADR 0002 spike results).
