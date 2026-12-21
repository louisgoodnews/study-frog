---
id: TASK-0325
type: task
title: "Rehearse: the setup should use the full width"
status: done
resolution: completed
priority: medium
story: null
milestone: null
blocked_by: []
blocks: []
relates_to: [TASK-0323, TASK-0324]
duplicate_of: null
references: []
commits: [5818ed4d]
pull_requests: []
labels: [ui]
created: 2026-12-04
updated: 2026-12-21
---

# TASK-0325: Rehearse: the setup should use the full width

## Description

In the Rehearse setup, the content leaves empty borders on the left and right. The setup should populate the full X extent of the window.

Area: `crates/studyfrog-ui/src/view/rehearse*`. Use the same full-width layout as TASK-0323 and TASK-0324.

## Definition of done

- [x] Code implemented
- [x] Unit and integration tests added or updated where the layout is testable
- [x] `scripts/check.sh` passes
- [x] Screenshots checked at narrow and desktop widths

## Resolution

When closed: what was delivered, with links to commits or PRs. When dropped: why.

## Screenshot check (2026-12-20)

Checked in the running app: the setup fills the content area at 1600 by 900 points (left and right margins about 20
points) and at 800 by 900 points (margins about 20 points), in English and in Arabic. In Arabic the bottom action rows
were cut off at 800 wide; that is BUG-0076, fixed in the same change. The screenshot box is left for the owner to close,
per DEC-0065.

## Progress (2026-12-21)

Unblocked: GAP-014 is resolved (2026-12-21). Still open: the owner's 800 px and 1600 px screenshot check.

## Progress (2026-12-21, owner check)

Owner screenshot check accepted (2026-12-21) for the screenshots at 1600x900 and 800x900 posted in chat. The 800 px and 1600 px checks of rehearse setup are done.
