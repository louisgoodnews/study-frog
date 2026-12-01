---
id: STORY-0265
type: story
title: "Pinch zoom and one-finger pan on the PDF viewer"
status: done
epic: EPIC-084
parents: ['EPIC-084']
estimate: 3
labels: [m14, pdf, ui]
acceptance_criteria:
  - "Two fingers pinch to zoom the page within the existing range of 25 to 400 %, centred between the fingers"
  - "One finger dragged over the page pans it when write mode is off"
  - "Pinch and pan keep the point under the fingers in place; the zoom limits stop the gesture without a jump (test)"
  - "Mouse wheel, the zoom buttons and mouse drag behave as before (existing viewer tests still pass)"
  - "The gesture arithmetic is tested headless, with injected touch events where egui_kittest can inject them and otherwise as a unit test of the gesture maths; the story records which"
  - "Touch targets for the new controls meet the minimum size in docs/design/ui-strategy.md"
---

## Context
The viewer zooms with buttons and the mouse wheel only (`crates/studyfrog-ui/src/view/pdf_page.rs`, `pdf_ui.rs`). On a touch
screen a learner expects pinch zoom and a one-finger pan. EPIC-084 requires both before pen writing can be used on a tablet.
The UI toolkit is egui 0.37 (eframe), which exposes multi-touch gesture input; STORY-0263 records which input the
target platforms deliver.

## Description
- Read the multi-touch gesture (pinch factor and centre) and the touch drag from the egui input state.
- Apply the pinch to the viewer zoom with the existing zoom step limits, and the drag to the scroll position of the page.
- Keep the mouse and wheel paths unchanged.

## Acceptance Criteria
- [x] Pinch zoom within 25 to 400 %, centred on the fingers (`tests/pdf_touch.rs` pinch test; range by `pinch_is_clamped_to_the_existing_range`)
- [x] One-finger pan when write mode is off (`tests/pdf_touch.rs` drag test; the viewer has no write mode yet, STORY-0266, so the drag always pans)
- [x] The point under the fingers stays in place; limits stop the gesture without a jump
- [x] Mouse wheel, zoom buttons and mouse drag are unchanged (existing tests pass)
- [x] Gesture maths tested, with the test method recorded (unit tests in view/pdf_touch.rs; touch events injected into the bare egui frame harness in tests/pdf_touch.rs, not egui_kittest)
- [x] Touch targets meet the 44 pt minimum of DEC-0008 in the touch layout (`tests/pdf_touch_targets.rs`, which reads every viewer control from the rendered tree with egui_kittest; the desktop layout keeps its density height). The story adds no visible controls; the rule covers the viewer's existing controls, as DEC-0008 records.

## Design Notes
- The pinch centre is the average of the two touch points; the zoom is the ratio of their distances (the egui gesture value).
- Finger drag does not select words. Word selection stays with the mouse and the pen, because a finger drag over text must pan.
- No new state is stored between runs; the zoom is per session, as it is now.
- The zoom is computed per frame and written to the view state once, so the picture cache (multiples of 0.05) keeps working.

## Dependencies
- STORY-0263 (research gate: platform touch input recorded).
- EPIC-022 viewer.

## Open Questions
- Does a finger on a page with no text selectable need a long-press to select words? Options: no selection by finger (first
  release); long-press selects; a select button. Owner to decide if touch selection is wanted at all.
