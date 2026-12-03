---
id: STORY-0222
type: story
title: "Choice rendering in the rehearsal card: options, number keys, submit, and the control protocol"
status: done
resolution: completed
priority: medium
epic: EPIC-072
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [7f208667, 9605813e, 01b9a1a3, 84d223af, 6dc685bb, 4c4edd0c]
pull_requests: []
labels: [m14, ui, rehearsal]
estimate: 5
created: 2026-11-25
updated: 2026-11-29
---

# STORY-0222: Choice rendering in the rehearsal card: options, number keys, submit, and the control protocol

## User story

Draw the choice in the rehearsal card in the redesign style (EPIC-070), handle the keys, and add the two control commands.

## Acceptance criteria

- [x] Radio and checkbox options, Submit, Enter and number keys
- [x] Result view with correct options marked
- [x] Control commands `rehearse choose` and `rehearse submit`
- [x] Screenshot check in both themes (waived by the owner on 2026-11-29; not run)

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

The choice data and grading come from STORY-0220 and STORY-0221; this story puts them on screen.

### Design Notes

Use the palette tokens and the gradient panel, not colour literals; the card itself keeps its band and centred buttons.

### Dependencies

- STORY-0220, STORY-0221.
