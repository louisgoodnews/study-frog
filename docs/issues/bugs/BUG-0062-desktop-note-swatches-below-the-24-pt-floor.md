---
id: BUG-0062
type: bug
title: "Desktop note colour swatches in the PDF viewer are 22 pt, below the 24 pt floor of DEC-0008"
status: backlog
epic: EPIC-084
parents: []
estimate: 1
labels: [m14, pdf, ui]
acceptance_criteria:
  - "Desktop note colour swatches in the PDF viewer are at least 24 pt, as DEC-0008 sets"
  - "A test asserts the desktop swatch size"
---

## Context
STORY-0265 raised the viewer's touch controls to 44 pt. The desktop note swatches stay at 22 pt, which is below the 24 pt
floor that DEC-0008 (accepted 2026-12-01) sets for controls. Found when closing STORY-0265 (2026-12-02).

## Description
Raise the desktop swatch size to 24 pt, without changing the touch layout.

## Acceptance Criteria
- [ ] Desktop note colour swatches in the PDF viewer are at least 24 pt, as DEC-0008 sets
- [ ] A test asserts the desktop swatch size

## Design Notes
- The touch layout is 44 pt and does not change.

## Dependencies
- STORY-0265 (done), DEC-0008 (accepted).

## Open Questions
None.
