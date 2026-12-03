---
id: BUG-0032
type: bug
title: "At 960 by 640 the Reports tab row is cut off at the right edge"
status: fixed
resolution: fixed
severity: major
priority: medium
epic: EPIC-060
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
labels: [m14, ui, report]
estimate: 2
created: 2026-11-22
updated: 2026-11-23
---

# BUG-0032: At 960 by 640 the Reports tab row is cut off at the right edge

## Observed behaviour

Found while auditing STORY-0178 (2026-11-22, display :92). At 960 by 640 the Reports tab row runs past the window: 'Habits' is cut to 'Hab' and 'Leeches' and 'Workload' are not visible. Screenshot `/tmp/claude-0/audit/g2/05-cognitive-960.png`. The Cognitive profile tab is the one this epic adds.

Let the tab row wrap onto a second line or scroll sideways at narrow widths. Reproduction: resize the window to 960 by 640, open Reports.

## Expected behaviour

- [x] At 960 by 640 every Reports tab (Performance to Workload) can be reached: the tab row wraps or scrolls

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

- Fixed on 2026-11-23. Cause: `view/reports.rs` put the nine tab buttons in one non-wrapping row. Fix: the row is `horizontal_wrapped`. Before: `/tmp/claude-0/layout/before-reports-960.png` (Habits cut to "Hab", Leeches and Workload off-screen). After: `/tmp/claude-0/layout/after3-home-960.png` (Reports at 960 by 640: all nine tabs visible, the last three on a second line). Test: `studyfrog-ui/tests/window_fit_layout.rs::every_reports_tab_is_inside_the_window_at_960_by_640`.
- None.

### Dependencies

- STORY-0178

### Open Questions

- None.
