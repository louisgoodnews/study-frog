---
id: STORY-0273
type: story
title: "Ask to keep or discard when cancelling a create dialog"
status: backlog
resolution: null
priority: medium
epic: EPIC-087
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: []
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-04
---

# STORY-0273: Ask to keep or discard when cancelling a create dialog

## User story

As a user who has typed part of a new item, I want to be asked whether to keep or discard it when I cancel,
so that I do not lose my work by accident.

## Acceptance criteria

- [ ] Cancelling a create dialog with unsaved input asks: Keep or Discard
- [ ] The question appears as a pop-up dialog or as a toast with Keep and Discard buttons
- [ ] Keep leaves the input in place; Discard closes the dialog and drops the input
- [ ] Cancelling an empty dialog closes it without asking
