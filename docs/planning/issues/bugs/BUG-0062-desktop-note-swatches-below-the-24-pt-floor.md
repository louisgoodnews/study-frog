---
id: BUG-0062
type: bug
title: "Desktop note colour swatches in the PDF viewer are 22 pt, below the 24 pt floor of DEC-0008"
status: fixed
resolution: fixed
severity: major
priority: medium
epic: EPIC-084
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [405ca4a7]
pull_requests: []
labels: [m14, pdf, ui]
estimate: 1
created: 2026-12-02
updated: 2026-12-02
---

# BUG-0062: Desktop note colour swatches in the PDF viewer are 22 pt, below the 24 pt floor of DEC-0008

## Observed behaviour

STORY-0265 raised the viewer's touch controls to 44 pt. The desktop note swatches stay at 22 pt, which is below the 24 pt
floor that DEC-0008 (accepted 2026-12-01) sets for controls. Found when closing STORY-0265 (2026-12-02).

Raise the desktop swatch size to 24 pt, without changing the touch layout.

## Expected behaviour

- [x] Desktop note colour swatches in the PDF viewer are at least 24 pt, as DEC-0008 sets
- [x] A test asserts the desktop swatch size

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

- The touch layout is 44 pt and does not change.

### Dependencies

- STORY-0265 (done), DEC-0008 (accepted).
