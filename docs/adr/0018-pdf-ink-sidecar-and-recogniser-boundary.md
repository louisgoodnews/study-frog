# ADR 0018: PDF ink in a sidecar file, and recognition behind a measured local boundary

- Status: **Proposed** (2026-12-07, awaiting the owner)
- Date: 2026-12-07
- Related: EPIC-084, STORY-0263, STORY-0264, STORY-0267, STORY-0268, DEC-0047, DEC-0012, DEC-0018, ADR 0009, ADR 0014, P9, P10
- Research: `docs/research/pdf-ink-and-recognition.md`

## Context

Users write on PDF pages. The ink must stay beside the PDF, never change the file, and follow the same rules as the highlights
and notes in `name.pdf.notes.toml` (`docs/specs/pdf.md`). Handwriting recognition is a separate, heavy step that must run locally by
default and never send ink anywhere without consent (ADR 0009).

## Decision

1. **Storage.** Strokes live in `name.pdf.ink.toml` beside the PDF: points in points from the top left of the page, 1-based pages in
   the file, 5 000 strokes per file, 500 per page, 2 000 points per stroke, width up to 20 points, and atomic writes. The marks file is
   not changed.
2. **Recogniser boundary.** Recognition is a function that takes the strokes of one page or selection and returns text. A candle-hosted
   model is the first candidate. Any second runtime, or any FFI library, needs its own ADR under P9.
3. **Cloud.** A cloud recogniser must meet ADR 0009 (named provider, consent, timeout, no silent retry, no key in the vault). None is chosen here.

## Consequences

- Easier: the marks file, its tests and its rename path are reused; the PDF is never touched.
- Harder: two sidecars per PDF stay in step; a rename made outside the app moves neither file.
- Not decided: which recogniser (measurement first, DEC-0047); pen pressure; the touch hardware first. These are owner questions.
- Reversal cost is low: the ink file is local and versioned (`version = 1`).
