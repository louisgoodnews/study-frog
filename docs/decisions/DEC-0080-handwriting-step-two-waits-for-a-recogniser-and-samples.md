# DEC-0080: Handwriting conversion step 2 waits for a recogniser, samples and a threshold; the review slice is kept

- **Status:** accepted with change (2026-12-21): the blockers are stale in part. The recogniser is on main (DEC-0092), the error threshold is DEC-0018 T3, the per-page budget is DEC-0099, and the approved hash is DEC-0094. The model files are not downloaded yet; that needs the owner's click (DEC-0090).
- **Date:** 2026-12-18
- **Decided by:** agent on STORY-0267 (branch `story-0267`), for owner review
- **Items affected:** STORY-0267, STORY-0263, DEC-0049, DEC-0012, ADR 0018
- **ADR:** none (ADR 0018 is still proposed and covers the recogniser boundary)

## Question

STORY-0267 is in progress: step 1 (convert page, review dialog with typed text, Save and Cancel, `source` key) is
built and committed. Its criteria 1, 3, 4, 5 and 7 are open. Which slice of the rest can be built now, and which part
must wait?

## Options

1. **Build the recogniser step now with a model that is not in the repository.** Not possible here: no handwriting
   model is cached (`~/.cache/huggingface` is absent), the research note (`docs/research/pdf-ink-and-recognition.md`)
   measured nothing, and no German or English sample set exists in the fixtures. A model download is outside this
   slice. Rejected.
2. **Build the parts that need no model.** The stroke-to-recogniser input form (criterion 1, selected strokes) and the
   item-page check (criterion 3) are buildable, but the input form has no consumer until a recogniser is chosen
   (DEC-0049 option 4 or 7), and the item-page link is already built (`studyfrog-ui/src/view/item_details/tab_properties/source.rs`)
   with no test for a converted note. Neither changes what the owner has to decide. Not built in this slice.
3. **Record the blocked part and keep the story in progress.** Chosen.

## Decision

Option 3. The first slice (step 1) stays as it is. Step 2 waits for four things, all owner or measurement work:

- a recogniser chosen by measurement (DEC-0049 option 4, TrOCR through candle, or option 7, manual entry only);
- a German and English handwriting sample set on the reference machine (DEC-0018);
- the error threshold, which the research note does not contain and which must not be invented (DEC-0012);
- the per-page budget for 200 strokes, which needs the recogniser's measured time (criterion 7).

Criteria 1 (selected strokes) and 3 (item-page and viewer check) are open for a different reason: the selection gesture
and an item-page test are not built. They are buildable later and do not depend on the recogniser.

## Build vs buy (P10)

The review and save path is built in our own code (`studyfrog-service/src/pdf_ink_note.rs`, `studyfrog-ui/src/pdf_ui/review.rs`).
Recognition is bought, not written: a candle model (TrOCR) or manual entry. No crate was added in this slice.

## Consequences

- STORY-0267 stays `in-progress`. Open criteria: 1, 3, 4, 5 and 7. Met and verified: 2, 6 and 8 (the criteria the
  step 1 tests cover).
- No recogniser code, model file or dependency is added. The review dialog remains the only entry point.
- The owner's open questions on STORY-0267 (keeping the handwriting image beside the note; manual fallback as the
  only first-release path) are unchanged and are listed in the story.
