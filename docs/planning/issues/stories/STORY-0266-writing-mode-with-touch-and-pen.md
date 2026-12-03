---
id: STORY-0266
type: story
title: "Writing mode: pen or finger writes without scrolling the page"
status: done
resolution: completed
priority: medium
epic: EPIC-084
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [70d2771e, e0743369]
pull_requests: []
labels: [m14, pdf, ui]
estimate: 3
created: 2026-12-01
updated: 2026-12-02
---

# STORY-0266: Writing mode: pen or finger writes without scrolling the page

## User story

- Connect the write mode toggle from STORY-0264 to the touch input: in write mode a touch drag is a stroke, not a pan.
- Keep a stroke open for its whole drag; a second finger down ends it.
- Keep the pointer type (pen, touch, mouse) on each stroke's input event so the pen and finger decision is a one-line change.
- Put undo, clear page and the toggle at touch-target size.

## Acceptance criteria

- [x] Touch drag in write mode strokes and does not pan or zoom (evidence: `tests/pdf_write_touch.rs`, `touch_drag_in_write_mode_strokes_and_does_not_pan_or_zoom`; with the pin disabled the page moves 80 x 50 pt, so the test bites)
- [x] Pinch and pan outside write mode still work (evidence: `tests/pdf_touch.rs`, 5 tests pass unchanged)
- [x] A second touch ends the stroke, adds no point (evidence: `tests/pdf_write_touch.rs`, `a_second_finger_ends_the_stroke_and_adds_no_point`; with the close disabled the test fails)
- [x] Undo, clear and the toggle are touch-sized (evidence: `tests/pdf_touch_targets.rs` measures Write, Undo and Clear page at 44 pt or more in the touch layout, from STORY-0265; this story did not change their sizes)
- [x] Pointer type is recorded per stroke input, tested (reworded by DEC-0010, accepted: the original "recognised as pen, not as touch" needs a pen path that DEC-0007 leaves to a later ADR). Evidence: `tests/pdf_write_touch.rs` (`touch_stroke_records_the_touch_pointer_type`, `mouse_stroke_records_the_mouse_pointer_type`); `tests/pdf_ink_pointer.rs` (`a_stroke_recorded_as_pen_keeps_that_kind_through_the_file`). Pen detection itself is out of v1.

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

STORY-0264 draws strokes with a mouse or pen. STORY-0265 pans with one finger. On a touch screen both gestures start from the
same finger drag, so a writing mode is needed to say which one a drag means. EPIC-084 requires a writing mode that does not
scroll the page.

### Design Notes

- Write mode is the mode from STORY-0264; this story only changes what a touch does inside it.
- The rule "the page never scrolls in write mode" is enforced in the input handler, not by disabling the scroll area, so the
  page keeps its place in the scroll state.
- Palm rejection is not in this story. A palm touch is treated as a stroke point until the owner answers the pen question in
  STORY-0263; the story notes the known gap.

### Dependencies

- STORY-0264 (write mode and strokes).
- STORY-0265 (pinch and pan to keep working outside write mode).

### Open Questions

- In write mode, should finger touch stroke, or only pen? Options: finger and pen both stroke (simplest); pen only, with the
  finger panning (needs the pen to be detectable on the target device); a toggle between the two. Depends on the hardware
  answer in STORY-0263. Owner to decide.
