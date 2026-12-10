---
id: TASK-0323
type: task
title: "Folders: the 'x items in view' panel should span the full width"
status: in-progress
resolution: null
priority: low
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [EPIC-074]
duplicate_of: null
references: [crates/studyfrog-ui/src/view/folders/status.rs]
commits: []
pull_requests: []
labels: [ui, folders]
created: 2026-12-04
updated: 2026-12-10
---

# TASK-0323: Folders: the 'x items in view' panel should span the full width

## Description

In the Folders view, the bottom status pill that reads "N items in view" (`draw` in
`crates/studyfrog-ui/src/view/folders/status.rs`) is sized to its text and sits at the right edge. It should
stretch across the available width, so the panel covers all the space in the X direction.

The pill is laid out right-to-left with a `Frame` that takes only its content's size. Make the frame fill the
row's width (for example by setting the width to `ui.available_width()`), keeping the text right-aligned or
centred as the design decides, and keep the selected-item variant ("... selected (...)") on the same panel.

## Definition of done

- [ ] Code implemented in `view/folders/status.rs`
- [ ] Unit and integration tests added or updated where the layout is testable
- [ ] `scripts/check.sh` passes
- [ ] Docs updated if behaviour changed

## Resolution

When closed: what was delivered, with links to commits or PRs. When dropped: why.

## Notes

Related to EPIC-074 (Folders). Verify visually with a screenshot of the Folders screen at phone and desktop widths.
