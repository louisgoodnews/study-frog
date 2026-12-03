---
id: BUG-0003
type: bug
title: "Create dialog header is crowded when the dialog is small"
status: fixed
resolution: fixed
severity: major
priority: medium
epic: EPIC-025
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [49ed8a15]
pull_requests: []
labels: [m10, ui]
estimate: 2
created: 2026-11-03
updated: 2026-11-13
---

# BUG-0003: Create dialog header is crowded when the dialog is small

## Observed behaviour

The owner tested 0.3.0 for a short while on 2026-11-03 and sent five screenshots with a list of observations: missing padding, a crowded Create dialog header, no confirmation when cancelling a filled dialog, no import suggestions, hard-to-read window buttons, no in-app exit button, a cramped streak and an overall dense UI.

In the normal-width Create dialog the type drop-down is squeezed to 'Ca' under the More and Enlarge buttons (screenshot 2); the enlarged dialog looks fine (screenshot 3).

## Expected behaviour

- [x] At the normal width the stack, the type and the buttons do not overlap or truncate the type name
- [x] The dialog's size, More and Close controls sit on their own right-aligned group that never overlaps the pickers

## Steps to reproduce

Not recorded separately before the move to `docs/planning/`.

## Environment

Not recorded separately before the move to `docs/planning/`.

## Root cause

Not recorded separately before the move to `docs/planning/`. See Notes.

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.
