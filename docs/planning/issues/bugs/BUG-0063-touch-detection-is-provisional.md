---
id: BUG-0063
type: bug
title: "Touch layout is chosen by the first touch event, which is a provisional rule"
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
commits: [bf5f5a58, 1b3527a5, 4e1226b4]
pull_requests: []
labels: [m14, pdf, ui]
estimate: 2
created: 2026-12-02
updated: 2026-12-02
---

# BUG-0063: Touch layout is chosen by the first touch event, which is a provisional rule

## Observed behaviour

STORY-0265 switches the PDF viewer to the 44 pt touch layout after the first touch event. That rule is provisional
(see the Implementation section of DEC-0008). Found when closing STORY-0265 (2026-12-02).

Decide, with a recorded decision in docs/decisions, how the app knows a layout is touch-capable (for example a
setting, the platform's pointer type, or the first touch event), and test the chosen rule.

## Expected behaviour

- [x] The rule that selects the touch layout is recorded in a decision record, with its options, and tested (DEC-0011; `touch_seen.rs` unit tests, `tests/touch_seen.rs`, `tests/app_touch_seen.rs`)
- [x] A device that reports no touch events keeps the desktop layout (`touch_seen::tests::a_device_with_no_touch_events_keeps_the_desktop_layout`)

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

- Propose options through a research agent before deciding, per the owner's instruction (decisions are recorded in docs/decisions).

### Dependencies

- STORY-0265 (done), DEC-0007 and DEC-0008 (accepted).
