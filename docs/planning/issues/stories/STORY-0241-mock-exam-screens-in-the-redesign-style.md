---
id: STORY-0241
type: story
title: "Mock exam screens (setup, exam view, result) in the redesign style"
status: done
resolution: completed
priority: medium
epic: EPIC-073
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [6e18afe1, 460a58bf, ec3d3b53, 756c26db, a7511215, 66009789, 0bebc977, e8fba99f, 5bbd882c]
pull_requests: []
labels: [m14, ui]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0241: Mock exam screens (setup, exam view, result) in the redesign style

## User story

The mock exam setup, the exam view and the exam result, which are not yet restyled (exam_result.rs and the mock exam views). Grading and the exam flow are not changed.

## Acceptance criteria

- [x] Redesign components on the screen
- [x] Behaviour and control-protocol answers unchanged
- [x] Tooltips on every text button
- [x] Screenshot check in both themes at 1280 by 800

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

EPIC-073 restyles every screen of the application. Screens already done: Home, stack page, library, rehearsal, reports, settings, help, calendar, board, diary, achievements, graph, assistant and classroom. This story covers a screen that is still in the old look.

### Design Notes

Presentation only. Colours come from palette_of or style_of; no literal font sizes.

### Dependencies

- STORY-0226 (palette tokens, done).
