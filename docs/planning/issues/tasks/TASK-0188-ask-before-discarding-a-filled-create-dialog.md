---
id: TASK-0188
type: task
title: "Ask before discarding a filled Create dialog"
status: done
resolution: completed
priority: medium
story: STORY-0072
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [49ed8a15]
pull_requests: []
labels: [m10, ui]
estimate: 2
created: 2026-11-03
updated: 2026-11-13
---

# TASK-0188: Ask before discarding a filled Create dialog

## Description

The owner tested 0.3.0 for a short while on 2026-11-03 and sent five screenshots with a list of observations: missing padding, a crowded Create dialog header, no confirmation when cancelling a filled dialog, no import suggestions, hard-to-read window buttons, no in-app exit button, a cramped streak and an overall dense UI.

Add a 'dirty' check on the form and a confirmation inside the dialog.

## Definition of done

- [x] When any field has content or a changed value, Cancel, the close button, Escape and a click outside ask 'Discard what you wrote?' with Keep editing and Discard
- [x] An untouched dialog closes at once

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.
