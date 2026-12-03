---
id: TASK-0092
type: task
title: "Native folder dialog for the vault"
status: done
resolution: completed
priority: medium
story: STORY-0035
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [1a7f9065]
pull_requests: []
labels: [m6, followup]
estimate: 3
created: 2026-10-30
updated: 2026-11-13
---

# TASK-0092: Native folder dialog for the vault

## Description

A decision from the owner review.

Native folder dialog for the vault.

## Definition of done

- [x] A Choose folder button on the welcome screen opens the native dialog and opens the chosen folder
- [x] The dialog is supplied by the app binary, so the UI crate and its tests do not link it

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

`ui::host::Host` carries the picker; `studyfrog-app::picker` uses `rfd` through the XDG desktop portal (no GTK). Cannot be exercised headlessly: a fake picker is tested; the real portal dialog has not been tried on a desktop session.
