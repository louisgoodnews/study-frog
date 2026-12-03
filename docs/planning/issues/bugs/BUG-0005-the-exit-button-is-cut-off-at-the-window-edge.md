---
id: BUG-0005
type: bug
title: "The exit button is cut off at the window edge"
status: fixed
resolution: fixed
severity: major
priority: medium
story: STORY-0073
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [c5fb9da1]
pull_requests: []
labels: [m11, ui]
estimate: 2
created: 2026-11-03
updated: 2026-11-13
---

# BUG-0005: The exit button is cut off at the window edge

## Observed behaviour

The owner sent this after trying 0.3.1 on 2026-11-03.

On the owner's screen the red close button was cut off at the right edge (screenshot): the bar's sections were laid out left to right with fixed widths, so wider content on the left pushed the right section out of the window.

## Expected behaviour

- [x] The window buttons are anchored to the window's right edge and are never pushed out of the window by the rest of the bar
- [x] A gap separates close from maximise so that a click aimed at one cannot land on the other

## Steps to reproduce

Not recorded separately before the move to `docs/planning/`.

## Environment

Not recorded separately before the move to `docs/planning/`.

## Root cause

Not recorded separately before the move to `docs/planning/`. See Notes.

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Design Notes

The right-hand buttons are laid out first, right to left, and the brand and search take the room that is left (`view/navbar.rs`). Test: the close button lies inside the window and has a gap to maximise.
