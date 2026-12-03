---
id: BUG-0036
type: bug
title: "Reminder toasts cover the Day view's '+ Add session' button"
status: fixed
resolution: fixed
severity: major
priority: medium
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [1249cf9b]
pull_requests: []
labels: [m14, calendar, ui]
estimate: 1
created: 2026-11-22
updated: 2026-11-23
---

# BUG-0036: Reminder toasts cover the Day view's '+ Add session' button

## Observed behaviour

Found while auditing STORY-0166 in the running app (2026-11-22). After the 24 h and 2 h homework reminders fired, two toasts stacked at the top right of the window and covered the blue "+ Add session" button on the Day view (`/tmp/claude-0/audit/g5/0166-day-kurzquiz.png`). The Console's description line was also covered by a single toast (`/tmp/claude-0/audit/g5/0150-console.png`). Toasts close only on their X, so the button stayed hidden until they were dismissed.

Keep the toast stack from covering the primary action of the screen: move the stack to a corner that does not hold the header action, or limit the number of visible toasts and let the page reserve their space. Check with two reminders on the Day view at 1280x800.

## Expected behaviour

- [x] With two or more reminder toasts showing, the Day view's '+ Add session' button and the Day view's header stay clickable
- [x] Toasts sit where they do not cover the page's primary action, or the page reserves room for them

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

- Fixed on 2026-11-23. Cause: the toast stack was anchored at the top right, under the header, where the Day view's "+ Add session" button sits. Fix: `view/toast.rs` anchors the stack at the bottom right, 44 px above the status bar, the placement STORY-0170 already gave the first-steps toast. Before: `/tmp/claude-0/layout/before-day-toasts-1280.png` (two toasts over "+ Add session"). After: `/tmp/claude-0/layout/after4-day-toasts-1280.png` (the button is clear; the toasts sit bottom right). Test: `studyfrog-ui/tests/window_fit_layout.rs::reminder_toasts_do_not_cover_the_day_views_add_session_button`.
- Touchpoints: the toast layer in `crates/studyfrog-ui/src/` (notice and toast rendering), `view/planner` (Day view header).
- Guardrails: P6 (≤ 250 lines per file).

### Dependencies

- STORY-0166

### Open Questions

- None.
