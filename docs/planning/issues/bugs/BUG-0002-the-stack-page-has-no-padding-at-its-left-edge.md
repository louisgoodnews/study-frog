---
id: BUG-0002
type: bug
title: "The stack page has no padding at its left edge"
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

# BUG-0002: The stack page has no padding at its left edge

## Observed behaviour

The owner tested 0.3.0 for a short while on 2026-11-03 and sent five screenshots with a list of observations: missing padding, a crowded Create dialog header, no confirmation when cancelling a filled dialog, no import suggestions, hard-to-read window buttons, no in-app exit button, a cramped streak and an overall dense UI.

The stack page (breadcrumb, title, tabs and Summary cards) touches the stack list on its left (screenshot 1).

## Expected behaviour

- [x] The content of the stack page has the same left and top margin as the other screens, at every window width
- [x] The Summary cards and rows keep a gap to the right edge and the scroll bar

## Steps to reproduce

Not recorded separately before the move to `docs/planning/`.

## Environment

Not recorded separately before the move to `docs/planning/`.

## Root cause

Not recorded separately before the move to `docs/planning/`. See Notes.

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.
