---
id: EPIC-084
type: epic
title: "PDF editor with touch support: handwritten notes on PDFs, converted into Markdown notes"
status: backlog
parents: []
labels: [m14, pdf, ui, md]
acceptance_criteria:
  - 'The PDF viewer accepts pen and touch input to write and draw on a page; strokes are stored per page, survive reopening the file, and never change the PDF itself'
  - 'Handwritten strokes can be converted into Markdown text, and the user reviews and edits the result before it is saved as a note linked to the PDF page'
  - 'The viewer works on a touch screen: pinch to zoom, one-finger pan, and a writing mode that does not scroll the page'
  - 'Handwriting recognition runs locally by default; any cloud recognition is opt-in and follows the assistant''s provider rules'
  - 'Research into recognition options and the PDF stroke format is recorded in docs/research/ before the stories start, with the chosen approach and its reasons'
---

## Context
The PDF viewer (M9, EPIC-022) displays and navigates PDFs but offers no way to write on them. Learners often annotate printed material by hand. Turning those handwritten notes into Markdown would bring them into the vault, where they can be searched, linked and rehearsed.

## Description
- Research: stroke storage alongside the PDF (a sidecar file, not a change to the PDF), handwriting recognition options that run locally, and conversion of recognised text into the Markdown the vault reads.
- Input: pen and touch handling in the PDF viewer, with a writing mode and zoom and pan that work on touch.
- Conversion: recognise the strokes, show the Markdown for review, then save it as a note linked to the page it came from.
- Privacy: the strokes and recognised text stay local unless the user opts in to a cloud recogniser.

## Acceptance Criteria
- [ ] Pen and touch annotations are stored per page as a sidecar and survive reopening
- [ ] Handwriting converts to Markdown that the user reviews before saving as a linked note
- [ ] Touch support: pinch zoom, one-finger pan, a writing mode that does not scroll
- [ ] Local recognition by default; cloud recognition is opt-in
- [ ] Research is recorded in docs/research/ before the stories start

## Design Notes
- The PDF file is never modified; annotations live beside it.
- Recognition is a hard general problem: a runtime or model is acceptable per P10, with the comparison recorded.
- The pdf crate and the ui crate own the viewer; the md crate owns the note format.

## Dependencies
- EPIC-022 (PDF documents) for the viewer this extends.
- EPIC-083 shares the local-model research for recognition.

## Decisions
- **2026-11-30 planning: six stories, ordered by dependency.** Created as `backlog`; none is `ready` or `in_progress`.
  1. `STORY-0263` research note (`docs/research/pdf-ink-and-recognition.md`), estimate 3. This is the epic's research gate:
     no other story leaves backlog until it is merged.
  2. `STORY-0264` write strokes on a PDF page, saved beside the file, estimate 5. Depends on 0263.
  3. `STORY-0265` pinch zoom and one-finger pan, estimate 3. Depends on 0263 only; can run in parallel with 0264.
  4. `STORY-0266` writing mode with touch and pen, estimate 3. Depends on 0264 and 0265.
  5. `STORY-0267` convert handwriting to a reviewed Markdown note, estimate 8. Depends on 0263 and 0264.
  6. `STORY-0268` opt-in cloud recognition under ADR 0009, estimate 3. Depends on 0267.
- **Viewer already has (TASK-0114, `docs/specs/pdf.md`).** Word highlights, click-placed notes, a `name.pdf.notes.toml`
  sidecar with points in top-left page coordinates, atomic writes and a 5 000 mark limit, and text search over marks. It has
  no freehand strokes, no touch gestures (zoom is buttons and wheel only) and no pen handling. The `source` key of TASK-0117
  notes is reused for converted notes.
- **Stroke storage (proposed, confirmed by STORY-0263).** A separate sidecar (`name.pdf.ink.toml`) rather than a new kind in
  the marks file, so the existing marks format and its limit stay unchanged. The research note makes the final call.
- **Recognition is local by default (epic criterion 4).** Cloud recognition is STORY-0268 and follows ADR 0009.
- **Not decided here, by instruction:** touch hardware, pen pressure and the handwriting recognition approach. They are
  open questions below and in STORY-0263.

- **2026-12-01 research note (`STORY-0263`, `docs/research/pdf-ink-and-recognition.md`, status `review`).** Recommends a separate stroke sidecar `name.pdf.ink.toml` (owner to confirm). No local recogniser is chosen: CPU time and German and English accuracy are unmeasured, and the note lists them as blocking. Unblocks on merge to main: `STORY-0264` (stroke schema) and `STORY-0265` (gated only by the merge). Subsequently (`2026-12-02`, `DEC-0007`–`DEC-0012`): `STORY-0264`, `STORY-0265`, and `STORY-0266` are `done`; `STORY-0267` Step 1 is `review` while Step 2 recognition awaits owner samples, error threshold, and recogniser measurement; `STORY-0268` stays `backlog` waiting on `STORY-0267` and owner provider/localhost decisions.

## Open Questions
- Which tablet or pen input must work first: a Windows touch screen, a Wacom-style pen, or finger only? Options: finger only
  (no pressure); pen through the OS pointer events; both. Owner to decide (STORY-0263).
- Does pen pressure change stroke width, get stored per point for later use, or get ignored? Owner to decide (STORY-0263).
- Which local handwriting recognition approach is acceptable on the reference machine, or is conversion shipped later with
  manual text entry as the only path? Owner to decide once STORY-0263 has measured options (STORY-0263).
- In write mode, does finger touch stroke, or only pen? Owner to decide (STORY-0266).
- Should finger drag select words, or only pan, on a touch screen? Owner to decide (STORY-0265).
- Should the converted note keep the handwriting image beside the text? Options: text only; image embedded in the note; image
  in a sidecar linked from the note. Owner to decide (STORY-0267).
- Is a cloud recogniser offered at all in the first release, and does a local model server on localhost count as cloud for
  the consent screen? Owner to decide (STORY-0268).
