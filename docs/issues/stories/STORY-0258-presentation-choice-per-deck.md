---
id: STORY-0258
type: story
title: "Presentation choice per deck"
status: backlog
epic: EPIC-082
parents: ['EPIC-082']
estimate: 3
labels: [m14, ui, app]
acceptance_criteria:
  - "The choice persists per deck"
  - "The default is the current behaviour"
  - "No code path assigns a learner type"
  - "A test covers the default"
---

## Context
Follow-up from EPIC-082 (learner types). The evidence review found no support for matching instruction to a learner type,
and supports retrieval practice and the modality effect for system-paced narration. See
[learner-types-report](../../research/learner-types-report.md), section 5.

## Description
The user picks the presentation of each deck: text-first, text with a diagram, or (later) audio.

## Acceptance Criteria
- [ ] The choice persists per deck
- [ ] The default is the current behaviour
- [ ] No code path assigns a learner type
- [ ] A test covers the default

## Design Notes
- Presentation only. The choice is a user setting, never inferred from the user.

## Dependencies
- EPIC-082 (reopened for these follow-ups, 2026-11-29).

## Open Questions
- None recorded for this story; the owner's EPIC-082 open questions apply.
