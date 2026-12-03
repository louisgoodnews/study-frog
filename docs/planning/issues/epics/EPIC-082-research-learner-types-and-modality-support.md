---
id: EPIC-082
type: epic
title: "Research into learner types (auditory, visual and others) and how StudyFrog could support them"
status: done
resolution: completed
priority: medium
milestone: MS-021
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [719273e0, ff1c4ec3, c48dd40d, 48f9b5ef, 207f6845, 02a44c8f]
pull_requests: []
labels: [m14, docs, rehearsal]
created: 2026-11-27
updated: 2026-12-01
---

# EPIC-082: Research into learner types (auditory, visual and others) and how StudyFrog could support them

## Summary

Learner-type labels (auditory, visual, kinesthetic and similar) are widespread, but controlled studies have repeatedly found that matching instruction to a claimed style does not improve learning, while multimodal presentation and retrieval practice do. StudyFrog should base any learner-type feature on that evidence, and should say so to the user.

- Collect and review the research on learner types, modality preference, multimodal learning and dual coding, with an explicit reading of the matched-style studies.
- Identify which StudyFrog features already use more than one modality (text, cards, diagrams, the PDF viewer, planned voice in EPIC-083) and where a user could pick a presentation.
- Propose how the app could support user-chosen modalities: which views, which rehearsal formats, and what to measure to see whether a choice helps that user.
- Keep the outcome honest: the app never assigns a learner type, and any claim about benefit is tested with the user's own results.

## Acceptance criteria

- [x] A research note in docs/research/ reviews the evidence, including the matched-style studies, with sources cited
- [x] The note separates supported from unsupported claims
- [x] A strategy sets out the user-chosen modality features, what the user chooses, and what is measured
- [x] Follow-up stories for the adopted parts are listed under Decisions

## Resolution

### Decisions

Research outcome: [learner-types-report](../../../research/learner-types-report.md). Matched-style benefit is **not supported** by the evidence reviewed; retrieval practice and the modality effect (for system-paced narration) are supported. Strategy section 5 of the report adopts user-chosen presentation and format, with no learner-type labels and an opt-in, randomised comparison on the user's own items.

Proposed follow-up stories (text only; to be filed as stories when prioritised):

- **Presentation choice per deck (proposed, `ui` / `app`)**: the user picks text-first, text with diagram, or (later) audio per deck.
  - AC: the choice persists per deck; the default is the current behaviour; no code path assigns a learner type; a test covers the default.
- **Rehearsal format choice (proposed, `rehearsal`)**: the user chooses flip, typed, cloze or match per session.
  - AC: every format is a retrieval format; the choice is stored per session; reports show which format was used.
- **Randomised format comparison, opt-in (proposed, `srs` / `report`)**: counterbalanced, seeded format assignment across items of one deck, with first-try accuracy and delayed recall logged.
  - AC: assignment is seeded and logged; the comparison is off by default; no benefit is shown below a stated minimum sample per arm; the figure shown carries an interval and the words "for your items, so far".
- **Evidence copy in the app (proposed, `ui` / `docs`)**: a short plain-language note that style preference does not predict benefit, linked to the report.
  - AC: copy reviewed against the report; no claim that a modality improves learning beyond the supported findings; linked from the help screen.

Open questions below are for the owner.

### Decisions

- 2026-11-29, owner: the report is accepted as done on its secondary sources. Read the primary papers before quoting an effect size.
- 2026-11-29, owner: the four proposed follow-ups are filed as STORY-0258 to STORY-0261. EPIC-082 is reopened until they are done.
- 2026-12-01, owner's rule above applied: every follow-up is done (STORY-0258, STORY-0259, STORY-0260, STORY-0261), so EPIC-082 is closed.

## Notes

### Design Notes

- Research output lives in docs/research/ (as ui-guidelines.md and learning-science.md do); the strategy in docs/specs/ once it is decided.
- No new crates; this epic is research and documents, and its stories are where code changes start.

### Dependencies

- EPIC-083 (voice) and EPIC-084 (PDF) supply two of the modalities.

### Open Questions

- Which modalities are in scope for v1.0.0, and which wait for later phases?
- How should a modality choice be measured without a separate study trial in the app?
