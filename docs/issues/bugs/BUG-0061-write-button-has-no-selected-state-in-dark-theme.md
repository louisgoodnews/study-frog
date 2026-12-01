---
id: BUG-0061
type: bug
title: "The selected Write button in the PDF viewer has no visible selected state in dark theme"
status: backlog
epic: EPIC-084
parents: []
estimate: 1
labels: [m14, pdf, ui]
acceptance_criteria:
  - "In dark theme the Write button shows a selected state that is distinct from the unselected state, checked in a 1280x800 screenshot"
  - "The light theme selected state is unchanged"
---

## Context
Found while finishing STORY-0264 (2026-12-02). In the dark-theme screenshot of the PDF viewer in write mode, the
selected Write button shows no visible selected state; in light theme it is highlighted.

## Description
Give the selected toolbar button a dark-theme selected state (the theme token used for selected buttons elsewhere).

## Acceptance Criteria
- [ ] In dark theme the Write button shows a selected state that is distinct from the unselected state, checked in a 1280x800 screenshot
- [ ] The light theme selected state is unchanged

## Design Notes
- Use the existing selected-button token; do not add a colour.

## Dependencies
- STORY-0264 (done).

## Open Questions
None.
