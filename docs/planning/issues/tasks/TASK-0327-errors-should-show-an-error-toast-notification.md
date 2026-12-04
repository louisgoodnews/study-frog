---
id: TASK-0327
type: task
title: "Errors should show an error toast notification"
status: backlog
resolution: null
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [ui, errors]
created: 2026-12-04
updated: 2026-12-04
---

# TASK-0327: Errors should show an error toast notification

## Description

Errors (for example the 'no randomness available' failure) are currently shown only as a red line in the
status bar or inside a dialog. Each error should also trigger an error toast notification, so the user sees it
even when the status bar or dialog is out of view.

## Definition of done

- [ ] Errors raise an error toast with the message and a dismiss action
- [ ] Unit tests cover the error-to-toast path
- [ ] `scripts/check.sh` passes

## Resolution

When closed: what was delivered, with links to commits or PRs. When dropped: why.
