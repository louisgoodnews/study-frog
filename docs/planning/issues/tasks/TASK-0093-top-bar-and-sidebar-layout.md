---
id: TASK-0093
type: task
title: "Top bar, sidebar and menus"
status: done
resolution: completed
priority: medium
story: STORY-0036
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [dbbf685e]
pull_requests: []
labels: [m8, ui]
estimate: 5
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0093: Top bar, sidebar and menus

## Description

Top bar, sidebar and menus.

## Definition of done

- [x] The bar has three sections that keep their place: brand and switchers on the left, search and Create in the middle, icon buttons on the right; without a vault only the brand and help show
- [x] Sidebar lists the screens and folds away; the vault switcher lists recent vaults; Create goes where the new thing is made; Help lists the keys; Profile shows the version and closes the vault
- [x] Every icon is drawn with shapes (the bundled fonts have no emoji and egui panics on a missing glyph) and has an accessible name

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`ui::chrome` (pure state and update), `view::{navbar, icons, popup, menus, sidebar}`. A menu closes on Escape or a click outside. Checked headless and by looking at the real window.
