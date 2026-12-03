---
id: BUG-0006
type: bug
title: "The roadmap is too small"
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

# BUG-0006: The roadmap is too small

## Observed behaviour

The owner sent this after trying 0.3.1 on 2026-11-03.

With items created today the chart was a few hundred pixels wide in a window of two thousand (screenshot).

## Expected behaviour

- [x] The roadmap chart takes the width and the height there is, even when the dates are close together
- [x] Rows, bars and text are larger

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

The pixels per day are at least the room divided by the span; the canvas is at least as tall as the room; rows are 38 points, bars 18, text 12 to 13. Test: a two-day bar is wider than 60 points.
