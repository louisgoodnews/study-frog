# DEC-0090: Handwriting recognition: measure the German TrOCR fine-tune, manual entry as the fallback

- **Status:** accepted (2026-12-20: the owner accepted the recommendation of the research note, "all decisions accepted")
- **Date:** 2026-12-20
- **Decided by:** the owner (chat); the options and the recommendation are the research agent's, in
  `docs/research/handwriting-options.md` (AGT-209, commit 156612ad)
- **Items affected:** STORY-0263 (criterion 2, the measurement, stays open), STORY-0267 (unblocked by this decision), DEC-0012,
  DEC-0018, DEC-0049
- **ADR:** none. A second runtime or a cloud recogniser would need its own decision (see "Not decided here")

## Question

Which handwriting recogniser does StudyFrog measure first, and what is the first-release fallback if it fails?

## Decision

1. **Measure one local candidate:** the German TrOCR fine-tune `fhswf/TrOCR_german_handwritten` (licence afl-3.0), run through
   candle. The English-only `microsoft/trocr-base-handwritten` runs as the control.
2. **Measure against DEC-0018:** the error bar is the one DEC-0018 sets (8 % character error rate on the owner's samples), and
   the per-page budget stays the placeholder of DEC-0018 until the owner changes it.
3. **Fallback:** manual text entry (DEC-0049 option 7) is the first-release fallback. It is used if the German model fails the
   error bar on the owner's samples, or misses the per-page budget on the reference machine.
4. **Not recommended now:** ML Kit, Windows Ink, Kraken, Tesseract and ocrs. Each needs its own ADR or platform decision first.

## Not decided here

The research note's section 6 lists the questions that the owner must answer one by one: the licence of the dataset, the
2.4 GB download, pinning the model revision and recording its SHA-256, the sample set, the per-page budget, the platform
choice, a second runtime, and the cloud question. The acceptance above does not answer them individually. Until each is
answered and recorded, the German model is downloaded only with the owner's click, and nothing is pinned to a revision that
has not been checked.

## Consequences

- STORY-0263 criterion 2 (the measurement on the owner's samples) remains open. Nothing in this decision measures anything.
- STORY-0267 may start on the pipeline: the recogniser behind an interface, the German model as its first implementation, and
  manual entry as the fallback.
