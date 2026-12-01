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

## Dependencies
- EPIC-082 (reopened for these follow-ups, 2026-11-29).

## Open Questions
- None recorded for this story; the owner's EPIC-082 open questions apply.

## Remaining
- The rehearsal run does not yet use the logged assignment (one format per run today), and no UI switch exists; the switch is `format_comparison` in `_stack.toml` only.
- Delayed recall at the scheduled review is not yet captured; only first-try outcomes are logged (`format_outcome`).
- Time per item and preference series are not yet logged.
