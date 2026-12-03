---
id: STORY-0231
type: story
title: "Swappable grading for multiple choice and multiple select: all-or-nothing, Zapechelnyuk, or count-based partial credit"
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
commits: [68d8da42, f877d5c1, 4d8df70c, 460a58bf, b41576a8, 13848baa]
pull_requests: []
labels: [m14, rehearsal, ui]
estimate: 5
created: 2026-11-25
updated: 2026-11-27
---

# STORY-0231: Swappable grading for multiple choice and multiple select: all-or-nothing, Zapechelnyuk, or count-based partial credit

## User story

Put the three schemes behind one pure function that returns a fraction in 0 to 1. The rehearsal engine multiplies the
item's maximum by the fraction; the suggested rating follows the fraction (full credit: Good; partial: Hard; none: Again).
The scheme is chosen by a global setting.

## Acceptance criteria

- [x] Three pure grading schemes
- [x] Zapechelnyuk rule as published, applied to several correct options as chosen (1/k when any correct option is chosen)
- [x] Count-based partial credit, never below zero
- [x] Global setting; all-or-nothing by default
- [x] Grade text states the scheme and the fraction; recorded score and rating follow it
- [x] Unit tests for each scheme, single and multiple, at the boundaries

## Resolution

Completed before the move to `docs/planning/`. Delivered in the commits listed in `commits`.

## Notes

### Context

Choice items are graded all-or-nothing (STORY-0221, reusing the mock exam rules). The owner asked (2026-11-25) for the
grading to be swappable: all-or-nothing, the Zapechelnyuk rule (Economics Letters 2015, "An axiomatization of multiple-choice
test scoring"), or count-based partial credit.

### Design Notes

- Zapechelnyuk, per the owner's choice: credit 1/k when any correct option is chosen, k being the number of options chosen.
  Picking more options dilutes credit. Nothing chosen earns zero.
- Count-based: (correct chosen - wrong chosen) / correct total, clamped to 0 and 1.
- Sources: Zapechelnyuk, A. (2015), Economics Letters 132, 24-27 (https://econpapers.repec.org/RePEc:eee:ecolet:v:132:y:2015:i:c:p:24-27); Persson (2023), METRON (https://ideas.repec.org/a/spr/metron/v81y2023i2d10.1007_s40300-022-00237-w.html).
- The setting lives with the other app settings in `studyfrog-core` (AppSettings), so it is per user, not per vault. Store it with the existing settings writer.

### Dependencies

- STORY-0220 (parser), STORY-0221 (grading path), STORY-0222 (rendering shows the grade).

### Open Questions

- None. The scheme is a global setting (decided 2026-11-25).
