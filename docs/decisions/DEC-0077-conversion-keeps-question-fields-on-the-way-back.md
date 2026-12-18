# DEC-0077: A conversion keeps a question's own fields on the way back; the file is still not rewritten

- **Status:** proposed (agent decision, awaiting owner review)
- **Date:** 2026-12-18
- **Decided by:** agent on STORY-0329 (slice 3, criterion 4), for owner review
- **Items affected:** STORY-0329, DEC-0076
- **ADR:** none

## Question

STORY-0329 criterion 4 asks that a conversion is reversible and keeps the item's review history. The slice-2 notes add
that a question's `accepted` answers, `rubric` and `min_score` were dropped when a question became a card, so a
question converted to a card and back was not the question it was. Must the round trip be lossless, and must the
conversion be written to the item's Markdown file for criterion 4 to hold?

## Options

1. **Persist the conversion to the file.** Rejected for now: criterion 4 does not say the file changes, and DEC-0076
   keeps the in-run conversion out of the file. Owner may still want it (it is open as a note on the story).
2. **Keep the question fields beside the card while it is a card.** Chosen. `question_to_card` returns the card with
   a `QuestionFields` value (`accepted`, `rubric`, `min_score`); `card_to_question` takes it back. The round trip is
   lossless, covered by `studyfrog-core/tests/convert.rs`. The caller holds the fields for the time the item is a card.

## Decision

Option 2. The in-run conversion (DEC-0076) only changes the presentation, so the run never drops these fields. The
pure conversion now keeps them too. Persisting the conversion to the file stays a separate owner decision.

## Consequences

- The `studyfrog-service` conversion calls take and return `QuestionFields`. Their only callers are tests today.
- Where the fields are kept between runs (in memory, the conversion log, or a sidecar) is not decided. Until the
  owner decides, a card converted in one session and back in another would lose them.
