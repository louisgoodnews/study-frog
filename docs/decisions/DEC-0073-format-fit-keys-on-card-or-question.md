# DEC-0073: The format-fit report keys on the item's card or question format

- **Status:** accepted (amended: Consequences updated for the item format now written at rating, and the response-mode caveat on accuracy).
- **Date:** 2026-12-16
- **Decided by:** AGT-206 (STORY-0329 slice 1), for owner review
- **Items affected:** STORY-0329, STORY-0260
- **ADR:** none

## Question

STORY-0329 asks for format fit: first-try accuracy by format. STORY-0260 already logs first-try outcomes by a format,
but that format is the presentation of a comparison (flip, type, cloze, match), chosen per run. A converted item moves
between a card and a question, which is a different thing. Which format does the fit report key on?

## Options

1. **Reuse the presentation format** (map card to flip and question to type). Rejected: a card assigned `type` by the
   comparison would be counted as a question, and the schema check on `format_outcome.format` allows only the four
   comparison words.
2. **Key on the item's card or question format**, stored with each first try in a new nullable column
   `format_outcome.item_format`, and log conversions in a new `format_conversion` table. Chosen.

## Decision

Option 2. The outcome path is the same `insert_outcome_row` as STORY-0260, so the logging is reused. Existing outcomes
have no item format and are left out of the fit report. Nothing writes the item format yet; the run engine does that in
the rehearsal slice of STORY-0329.
