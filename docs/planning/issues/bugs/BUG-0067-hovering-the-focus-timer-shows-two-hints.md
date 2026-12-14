---
id: BUG-0067
type: bug
title: "Hovering the focus timer shows two hints"
status: fixed
resolution: fixed
severity: minor
priority: low
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [18c4adc]
pull_requests: []
labels: [ui, tooltips]
created: 2026-12-04
updated: 2026-12-14
---

# BUG-0067: Hovering the focus timer shows two hints

## Observed behaviour

Hovering over the focus timer icon in the top bar shows two tooltips. One names only the focus timer, and the
other names it and explains what it does.

## Expected behaviour

One hint, with the name and the explanation.

## Steps to reproduce

1. Hover over the focus timer icon in the top bar.

## Resolution

Fixed on `main` by 18c4adc, which left the pill with one hover text. Verified on 2026-12-14 by running the app under
a virtual display and hovering with the pointer: the idle pill and the running pill each show one hint, "Focus timer"
then "Shows the timer for focused study." The unfinished AGT-101 branch was not used.
