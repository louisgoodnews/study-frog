---
id: BUG-0063
type: bug
title: "Touch layout is chosen by the first touch event, which is a provisional rule"
status: backlog
epic: EPIC-084
parents: []
estimate: 2
labels: [m14, pdf, ui]
acceptance_criteria:
  - "The rule that selects the touch layout is recorded in a decision record, with its options, and tested"
  - "A device that reports no touch events keeps the desktop layout"
---

## Context
STORY-0265 switches the PDF viewer to the 44 pt touch layout after the first touch event. That rule is provisional
(see the Implementation section of DEC-0008). Found when closing STORY-0265 (2026-12-02).

## Description
Decide, with a recorded decision in docs/decisions, how the app knows a layout is touch-capable (for example a
setting, the platform's pointer type, or the first touch event), and test the chosen rule.

## Acceptance Criteria
- [ ] The rule that selects the touch layout is recorded in a decision record, with its options, and tested
- [ ] A device that reports no touch events keeps the desktop layout

## Design Notes
- Propose options through a research agent before deciding, per the owner's instruction (decisions are recorded in docs/decisions).

## Dependencies
- STORY-0265 (done), DEC-0007 and DEC-0008 (accepted).

## Open Questions
None.
