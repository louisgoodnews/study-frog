# DEC-0004: Rehearsal formats: cloze and match are runs; labels say retrieval or recognition

- **Status:** accepted
- **Date:** 2026-12-01
- **Decided by:** owner
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0259, EPIC-082
- **ADR:** none

## Context
Learner-type research found no support for matching instruction to a learner type, and supports retrieval practice.
STORY-0259 asked for a per-session rehearsal format choice. Cloze was only a card rendering, and match was a separate drill.

## Options
- Flip and type only; file cloze and match later.
- Add a stored cloze-only filter and a match run mode (chosen, owner decision 2026-11-30).
- Keep the labels as they were, or label every format "retrieval" (chosen for flip, type, cloze, exam; match is
  labelled "recognition" because it asks the learner to pick a tile rather than produce the answer).

## Decision
Flip, type, cloze and exam are labelled "retrieval". Match is labelled "recognition" in reports. No code path picks a
format from anything except the user's choice; no learner type is read or inferred.

## Consequences
Reports show the label. The format comparison (STORY-0260) assigns formats only when the user turns it on.
