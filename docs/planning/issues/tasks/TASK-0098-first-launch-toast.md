---
id: TASK-0098
type: task
title: "A clickable notification on first launch"
status: done
resolution: completed
priority: medium
story: STORY-0037
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [015d4bcb]
pull_requests: []
labels: [m8, ui]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0098: A clickable notification on first launch

## Description

First launch: a clickable notification.

## Definition of done

- [x] With no vault to reopen the app shows a welcome page and a toast; clicking the toast opens the vault dialog
- [x] The welcome page has no path field; the path field, Choose folder and recent vaults are in the vault dialog
- [x] A vault that opens closes the dialog and clears the toasts

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`modal::Toast`, `view::toast`, `view::welcome`.

### Dependencies

TASK-0097.
