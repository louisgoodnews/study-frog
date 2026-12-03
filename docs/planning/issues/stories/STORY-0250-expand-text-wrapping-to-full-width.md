---
id: STORY-0250
type: story
title: "Expand prose and card text wrapping to full available container width"
status: done
resolution: completed
priority: medium
epic: EPIC-073
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [7baefe35, 0be9aeff, d745b63d]
pull_requests: []
labels: [m14, ui]
estimate: 2
created: 2026-11-26
updated: 2026-11-26
---

# STORY-0250: Expand prose and card text wrapping to full available container width

## User story

Remove overly narrow `typo::measure(ui)` width caps on rendered Markdown/card text blocks so text expands cleanly across the full available width of its enclosing card or panel (`TASK-0313`).

## Acceptance criteria

- [x] Rendered card prompts, card answers, and Markdown previews in Rehearse and Item views wrap to the full available card/column width instead of wrapping prematurely at ~45% width
- [x] Text wrapping adapts responsively on window resize with balanced padding inside cards
- [x] Headless UI tests verify full-width text wrapping in Rehearse cards and previews

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Reported by the user with a screenshot of the Rehearse screen: card answer text (`"Nicht beobachtbare Parameter, die sich mit einer bestimmten Wahrscheinlichkeit im Antwortverhalten von Personen zeigen."`) wraps prematurely at roughly half the card width, leaving a wide blank region on the right of the full-width Rehearse card.

### Design Notes

- Child task: `TASK-0313`
- Review any existing reading-measure tests (e.g. `reading_measure_ui.rs`, `editor_measure_ui.rs`) and align expectations with the full-width wrapping requirement.

### Dependencies

- `EPIC-073`
