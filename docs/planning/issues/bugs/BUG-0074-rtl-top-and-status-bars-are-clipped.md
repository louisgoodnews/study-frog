---
id: BUG-0074
type: bug
title: "In a right-to-left language the top bar and the status bar are clipped"
status: fixed
resolution: fixed
priority: medium
severity: major
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0073]
duplicate_of: null
references: [DEC-0086]
commits: [e2dd173b]
pull_requests: []
labels: [ui, i18n, rtl, layout]
created: 2026-12-20
updated: 2026-12-20
---

# BUG-0074: In a right-to-left language the top bar and the status bar are clipped

## Observed behaviour

With Arabic selected, the top bar is only about 20 points tall. Its window buttons, the help button
and the brand are cut off. The status bar at the bottom is clipped in the same way, so "No vault
open" sits on the window's bottom edge.

## Expected behaviour

Both bars have the same height as in English, and everything in them is fully visible.

## Cause

The mirrored layout (DEC-0086) puts the contents of a panel in a child interface (`mirror::child`).
A child does not count toward its parent panel's height, so a panel built on it collapses to its
minimum height.

## Resolution

The top and status bars now build their contents with `mirror::within`, which runs the right-to-left
part in a scope that advances the panel. The panel then takes the height of its contents, as it does
in English. Verified in the running app: the Arabic top and status bars are fully visible.

The window buttons stay on the left in Arabic. That is the mirror of the top bar, as in DEC-0086,
and is not part of this bug.
