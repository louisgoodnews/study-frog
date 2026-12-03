---
id: BUG-0061
type: bug
title: "The selected Write button in the PDF viewer has no visible selected state in dark theme"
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
commits: [7fb863a7]
pull_requests: []
labels: [m14, pdf, ui]
estimate: 1
created: 2026-12-02
updated: 2026-12-02
---

# BUG-0061: The selected Write button in the PDF viewer has no visible selected state in dark theme

## Observed behaviour

Found while finishing STORY-0264 (2026-12-02). In the dark-theme screenshot of the PDF viewer in write mode, the
selected Write button shows no visible selected state; in light theme it is highlighted.

Give the selected toolbar button a dark-theme selected state (the theme token used for selected buttons elsewhere).

## Expected behaviour

- [x] In dark theme the Write button shows a selected state that is distinct from the unselected state, checked in a 1280x800 screenshot
- [x] The light theme selected state is unchanged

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

- Use the existing selected-button token; do not add a colour.

### Dependencies

- STORY-0264 (done).
