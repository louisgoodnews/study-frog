---
id: STORY-0260
type: story
title: "Randomised format comparison, opt-in"
status: in_progress
epic: EPIC-082
parents: ['EPIC-082']
estimate: 8
labels: [m14, srs, report]
acceptance_criteria:
  - "Assignment is seeded and logged"
  - "The comparison is off by default"
  - "No benefit is shown below a stated minimum sample per arm"
  - "The figure shown carries an interval and the words 'for your items, so far'"
---

## Context
Follow-up from EPIC-082 (learner types). The evidence review found no support for matching instruction to a learner type,
and supports retrieval practice and the modality effect for system-paced narration. See
[learner-types-report](../../research/learner-types-report.md), section 5.

## Description
An opt-in, counterbalanced comparison of formats across the items of one deck, with first-try accuracy and delayed recall logged.

## Acceptance Criteria
- [x] Assignment is seeded and logged
- [x] The comparison is off by default
- [x] No benefit is shown below a stated minimum sample per arm
- [x] The figure shown carries an interval and the words 'for your items, so far'

## Design Notes
- Learner-type labels are not used. The comparison is about formats for the user's own items.
- Delayed recall needs no second scheduler. The first try sets the item's due date through the deck's existing
  review scheduler (FSRS or SM-2, as the deck is set). The delay is therefore the interval that scheduler chooses.
  The delayed recall is the first scheduled rating of the item in a later run at or after that due date, logged once
  per item, with its format and run (`format_outcome.kind = 'delayed'`). Nothing is scheduled outside the review queue.
- Time per item is logged only where the run measures it: the time to the first response, for the first try and the
  delayed recall alike. A run without a measured latency logs none.
- The switch is the "Format comparison" item of a deck's "More actions" menu on its stack page, beside the
  presentation choice. It is off by default and writes `format_comparison` in the deck's `_stack.toml`.

## Dependencies
- EPIC-082 (reopened for these follow-ups, 2026-11-29).

## Open Questions
- None recorded for this story; the owner's EPIC-082 open questions apply.

## Remaining
- Screenshot of the stack page's switch in light and dark is not taken. The switch sits in an open menu, and the
  control socket has no click command, so the picture needs a person or a desktop automation step. The switch is
  covered by a UI test (`the_format_comparison_switch_is_off_by_default_and_asks_for_the_change`) instead.
- Preference series are not logged (not part of this step).
