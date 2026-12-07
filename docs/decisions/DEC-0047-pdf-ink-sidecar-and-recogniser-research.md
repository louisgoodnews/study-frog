# DEC-0047: Strokes go in a sidecar file; the recogniser is chosen only after measurement

- **Status:** proposed (the owner moves it to accepted; see the open questions below)
- **Date:** 2026-12-07
- **Decided by:** coordinator, from the research in `docs/research/pdf-ink-and-recognition.md`
- **Research:** `docs/research/pdf-ink-and-recognition.md` (STORY-0263, sections 3 to 7); DEC-0012 (recognition approach), DEC-0018 (sample plan and threshold)
- **Items affected:** STORY-0263, STORY-0264, STORY-0267, STORY-0268, EPIC-084
- **ADR:** `docs/adr/0018-pdf-ink-sidecar-and-recogniser-boundary.md`

## Question

Where do handwritten strokes on a PDF page live, and which local handwriting recogniser should STORY-0267 use?

## Options

1. **Stroke storage: a new sidecar `name.pdf.ink.toml`.** Strokes in their own file beside the PDF. Cost: one more sidecar to keep in step.
2. **Stroke storage: a new kind in `name.pdf.notes.toml`.** One file per PDF. Cost: mixes point lists into the rectangle format and its 5 000 mark limit.
3. **Stroke storage: a PDF `/Ink` annotation.** Cost: changes the PDF, which EPIC-084 and `docs/specs/pdf.md` forbid.
4. **Recogniser: TrOCR through candle, measured first.** Fits the candle dependency; English-only training, no German figure, CPU cost unmeasured.
5. **Recogniser: Windows Ink.** Windows only, language-pack dependent, offline use not stated.
6. **Recogniser: ocrs, or Tesseract through FFI.** ocrs targets Latin print and handwriting is unproven; Tesseract needs an FFI boundary (P9).
7. **No conversion in the first release; manual text entry in the review dialog.**

## Decision

1. Strokes are stored in the sidecar `name.pdf.ink.toml` (option 1). It is already built (`crates/studyfrog-config/src/pdf_ink.rs`);
   the schema as built is in `docs/research/pdf-ink-and-recognition.md`, section 10.
2. No local recogniser is chosen. The next step is to measure TrOCR through candle (option 4) on the reference machine with German and
   English samples under DEC-0018, and to take option 7 if it misses the budget or the threshold. Options 5 and 6 need an ADR before use.
3. Cloud recognition is listed against ADR 0009 and not chosen (`docs/research/pdf-ink-and-recognition.md`, section 5).

## Rationale

- Option 1 keeps the marks file and its 5 000 limit unchanged, reuses its atomic-write and rename code, and leaves the PDF alone.
- No CPU time or accuracy figure exists for any recogniser (none was measured, no model is cached, no samples are in the repository).
  A choice now would be a guess, so the research names the blocking unknowns instead.
- P10: the stroke format is built in our own code; recognition is bought (a candle model or an OS service), not written.

## Consequences

- STORY-0267 criteria 1, 3, 4, 5 and 7 stay open until the measurements exist. STORY-0263 criterion 2 stays open for the same reason.
- The owner decides, and this DEC does not: (a) touch hardware that must work first; (b) whether pen pressure is stored (the point
  format has no pressure field; the `pointer` field reserves `pen`); (c) the first-release fallback when no recogniser passes;
  (d) whether finger input writes or only the pen writes (the research recommends pen writes); (e) whether a model server on localhost
  counts as cloud (STORY-0268); (f) which cloud recogniser, if any, is offered (STORY-0268); (g) whether a converted note keeps the
  handwriting image (STORY-0267).
- The research note's older schema (section 3.2, with an 8 MB limit and `pdf_sha256` checks) is superseded in part by the built
  format. Section 10 of the note gives the built schema; the 8 MB limit is not in the code.
