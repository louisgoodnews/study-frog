# DEC-0076: A conversion during a run changes the presentation and is logged; the item file is not rewritten yet

- **Status:** proposed (agent decision, awaiting owner review)
- **Date:** 2026-12-18
- **Decided by:** agent on STORY-0329 (slice 2, rehearsal conversion), for owner review
- **Items affected:** STORY-0329, DEC-0073
- **ADR:** none

## Question

STORY-0329 asks that a card can be turned into a question, and back, during a rehearsal, and that the run goes on
with the converted item. The story also asks that the conversion is persisted to the item's Markdown file, is
reversible, and does not lose review history. Should the in-run conversion rewrite the file now?

## Options

1. **Rewrite the item file on each conversion.** Rejected for this slice: it changes the file under a run that is
   still reading it, needs the lossless round trip of a question's `accepted`, `rubric` and `min_score` first (open in
   the story), and a card that becomes a question would be re-indexed mid-run.
2. **Change the presentation in the run and log the conversion.** Chosen. A card becomes a question by being
   answered by typing; a question becomes a card by being flipped. The item keeps its uid, its review history and its
   content (the answer text is the reference answer). Each conversion is logged in `format_conversion` with its run.
   The item's own format is read at rating time (`studyfrog_store::format_fit_presented::presented_fit`): the last
   conversion in that run, else the item's indexed kind. So an outcome carries the format it was presented in.

## Decision

Option 2. The file is not rewritten by a conversion yet. Persisting to the file, the lossless round trip and the
creation-menu and end-of-run suggestions stay open on STORY-0329. Until then a converted item is converted for the
run it was converted in only.

## Consequences

- The format-fit outcomes exist only for items the comparison (STORY-0260) assigns; the report stays empty for the
  rest until outcomes are logged for every rated item (open).
- A converted item is shown in its converted format in the same run; the next run shows its own format again.
