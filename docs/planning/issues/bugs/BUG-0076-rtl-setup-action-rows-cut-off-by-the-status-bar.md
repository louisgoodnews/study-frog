---
id: BUG-0076
type: bug
title: "In a right-to-left language the setup's bottom action rows are cut off"
status: fixed
resolution: fixed
priority: medium
severity: major
story: null
task: TASK-0325
milestone: null
blocked_by: []
blocks: []
relates_to: [BUG-0074]
duplicate_of: null
references: [DEC-0086]
commits: [9a5b56e9]
pull_requests: []
labels: [ui, i18n, rtl, layout]
created: 2026-12-20
updated: 2026-12-20
---

# BUG-0076: In a right-to-left language the setup's bottom action rows are cut off

## Observed behaviour

With Arabic chosen, the Rehearse setup's bottom rows (Mock exam, Learn modes, Math drill, Next: configure
and the rest) sit under the status bar at 800 points wide. Only the top of each button shows. In English the
same rows are fully visible.

## Expected behaviour

The rows are fully visible, as in English.

## Cause

The same cause as BUG-0074: the setup navigation panel built its contents in a mirrored child
(`mirror::child`), which does not count toward the panel's height, so the panel stayed at its minimum height.

## Resolution

The setup navigation panel uses `mirror::within`, as the top and status bars do (BUG-0074). Verified in the running
app at 800 by 900 points, in Arabic and in English.
