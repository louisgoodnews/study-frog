---
id: TASK-0328
type: task
title: "Reports: tab views should expand in X within the tabs"
status: dropped
resolution: wont-do
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [101ede43]
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-17
---

# TASK-0328: Reports: tab views should expand in X within the tabs

## Description

In the Reports view the content of every report tab should expand in the X direction within its tab.

Area: `crates/studyfrog-ui/src/view/reports*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [ ] Code implemented
- [ ] Unit and integration tests added or updated where the layout is testable
- [ ] `scripts/check.sh` passes
- [ ] Screenshots checked at narrow and desktop widths

## Resolution

Closed as won't do by the owner (2026-12-17). The tile wrap for the Performance tab was merged (commit 101ede43, merge fdd944fe), and the 800 px overflow it fixed is gone. The 1600 px check was never made: the display caps the window at about 960x540, so the bottom-right card was not verified. No further work is planned under this item.
