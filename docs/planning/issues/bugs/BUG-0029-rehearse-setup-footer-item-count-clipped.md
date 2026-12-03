---
id: BUG-0029
type: bug
title: "In the rehearse setup footer the item count is cut off at the right edge at 1280 by 800"
status: fixed
resolution: fixed
severity: major
priority: medium
epic: EPIC-059
story: null
task: null
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [861d5223]
pull_requests: []
labels: [m14, ui, rehearse]
estimate: 1
created: 2026-11-22
updated: 2026-11-22
---

# BUG-0029: In the rehearse setup footer the item count is cut off at the right edge at 1280 by 800

## Observed behaviour

Found while auditing the Memory game entry point (STORY-0175, 2026-11-22, display :91). The footer of the rehearse setup's What step reads "11 item" with its last letters clipped at the window edge. Screenshots: `/tmp/claude-0/audit/g1/02-rehearse-1280.png` ("11 item"), `/tmp/claude-0/audit/g1/04-after-close.png` ("10 item").

**Fix (2026-11-22).** The setup's footer row wraps (`view/setup.rs` `navigation`), so the item count is never cut off and sits beside Next when there is room. Running app at 1280 by 800: "12 items match" is fully visible beside "Next: configure" (`/tmp/claude-0/fix1/0029-after-1280.png`); at 960 by 640 the Next button is now also in view (`/tmp/claude-0/fix1/0029-after-960.png`). Before: `/tmp/claude-0/fix1/0029-before.png`.

Let the footer wrap or shrink the chip row so the count fits. Reproduction: open Rehearse at 1280 by 800 with a vault holding ten or more items.

## Expected behaviour

- [x] At 1280 by 800 the item count in the rehearse setup footer is fully visible beside the Next button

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

- None.

### Dependencies

- STORY-0175 / EPIC-059

### Open Questions

- None.
