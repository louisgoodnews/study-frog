---
id: STORY-0259
type: story
title: "Rehearsal format choice per session"
status: done
epic: EPIC-082
parents: ['EPIC-082']
estimate: 5
labels: [m14, rehearsal]
acceptance_criteria:
  - "Every format is labelled as retrieval or recognition in reports, and match is labelled recognition"
  - "The choice is stored per session"
  - "Reports show which format was used"
---

## Context
Follow-up from EPIC-082 (learner types). The evidence review found no support for matching instruction to a learner type,
and supports retrieval practice and the modality effect for system-paced narration. See
[learner-types-report](../../research/learner-types-report.md), section 5.

## Description
The user chooses the rehearsal format per session: flip, typed, cloze or match.

## Acceptance Criteria
- [x] Every format is labelled as retrieval or recognition in reports, and match is labelled recognition
- [x] The choice is stored per session
- [x] Reports show which format was used

## Design Notes
- Formats already exist; this story only lets the user choose one per session.

## Dependencies
- EPIC-082 (reopened for these follow-ups, 2026-11-29).

## Open Questions
- None recorded for this story; the owner's EPIC-082 open questions apply.

## Decisions
- 2026-11-30, owner: Match stays a run format. It is labelled as recognition in reports (matching pairs among tiles), not as retrieval. The acceptance criterion is amended to match: every format is labelled as retrieval or recognition in reports, and match is labelled recognition.
- 2026-11-30, owner: flip, type, cloze and exam are labelled as retrieval in reports ("Flip (retrieval)", "Type (retrieval)", "Cloze (retrieval)", "Exam (retrieval)"); match stays "Match (recognition)". The criterion is verified by `run_format.rs` (labels) and the Reports > Runs screenshots in light and dark.
