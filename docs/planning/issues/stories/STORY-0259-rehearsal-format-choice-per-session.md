---
id: STORY-0259
type: story
title: "Rehearsal format choice per session"
status: done
resolution: completed
priority: medium
epic: EPIC-082
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [02a44c8f, 06ad57fd, df4ab61e, cacc35a8, ea6b479b]
pull_requests: []
labels: [m14, rehearsal]
estimate: 5
created: 2026-11-29
updated: 2026-12-01
---

# STORY-0259: Rehearsal format choice per session

## User story

The user chooses the rehearsal format per session: flip, typed, cloze or match.

## Acceptance criteria

- [x] Every format is labelled as retrieval or recognition in reports, and match is labelled recognition
- [x] The choice is stored per session
- [x] Reports show which format was used

## Resolution

### Decisions

- 2026-11-30, owner: Match stays a run format. It is labelled as recognition in reports (matching pairs among tiles), not as retrieval. The acceptance criterion is amended to match: every format is labelled as retrieval or recognition in reports, and match is labelled recognition.
- 2026-11-30, owner: flip, type, cloze and exam are labelled as retrieval in reports ("Flip (retrieval)", "Type (retrieval)", "Cloze (retrieval)", "Exam (retrieval)"); match stays "Match (recognition)". The criterion is verified by `run_format.rs` (labels) and the Reports > Runs screenshots in light and dark.

## Notes

### Context

Follow-up from EPIC-082 (learner types). The evidence review found no support for matching instruction to a learner type,
and supports retrieval practice and the modality effect for system-paced narration. See
[learner-types-report](../../../research/learner-types-report.md), section 5.

### Design Notes

- Formats already exist; this story only lets the user choose one per session.

### Dependencies

- EPIC-082 (reopened for these follow-ups, 2026-11-29).

### Open Questions

- None recorded for this story; the owner's EPIC-082 open questions apply.
