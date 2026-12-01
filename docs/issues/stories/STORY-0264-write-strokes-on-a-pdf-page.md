---
id: STORY-0264
type: story
title: "Write strokes on a PDF page and keep them beside the file"
status: done
epic: EPIC-084
parents: ['EPIC-084']
estimate: 5
labels: [m14, pdf, ui]
acceptance_criteria:
  - "A write mode in the PDF viewer draws a stroke with a mouse or pen drag; the stroke is shown on the page at the current zoom"
  - "Strokes are saved per page in the sidecar named in docs/research/pdf-ink-and-recognition.md, written atomically; the sidecar is removed when the last stroke goes"
  - "After closing and reopening the PDF the same strokes show at the same place on the page, at two different zoom levels (test)"
  - "The PDF file is byte-identical after strokes are drawn, undone, erased and saved (test compares SHA-256)"
  - "Undo of the last stroke and an erase of one stroke work; a limit on strokes per page and per file is enforced with a sentence that names it"
  - "A damaged stroke file is reported with its line and the viewer still opens, as the marks file does"
  - "Every file touched stays under 250 lines and the strokes module has no inherent impl block (scripts/check.sh)"
---

## Context
The viewer can highlight words and place notes (TASK-0114), but it cannot draw. EPIC-084 needs freehand strokes stored per
page without changing the PDF. This is the first user-visible slice of the epic: a learner can write on a page and find the
writing again later. It uses the stroke format that STORY-0263 records.

## Description
- Config: parse and render the stroke file (plain data: page, strokes, points, width and colour), mirroring
  `crates/studyfrog-config/src/pdf_marks.rs`.
- Service: load and save beside the PDF, with an atomic write and removal when empty, mirroring the marks service in
  `crates/studyfrog-service/src/pdf_marks.rs`.
- UI: a write mode with a toggle; while it is on, a mouse or pen drag collects points in page coordinates and paints the
  stroke at the current zoom; undo, erase one stroke, and a clear of the page.
- Stored points are in points from the top left of the page (as `docs/specs/pdf.md` describes for words and marks), so a stroke
  does not move when the zoom changes.

## Acceptance Criteria
- [x] Write mode draws with a mouse or pen drag, shown at the current zoom (screenshots `pdf-ink:bio/sample.pdf@100` in light and dark at 1280x800; the stroke is on the page in both)
- [x] Strokes are saved per page in the sidecar, written atomically, removed when the last stroke goes (`tests/pdf_ink.rs`)
- [x] Reopening shows the same strokes in the same place at two zoom levels (`tests/pdf_ink.rs`, reopen and zoom placement tests)
- [x] The PDF bytes are unchanged (SHA-256 test, `tests/pdf_ink.rs`)
- [x] Undo, single-stroke erase and the per-page and per-file limit work and name the limit (`tests/pdf_ink.rs`)
- [x] A damaged stroke file is reported with its line; the viewer opens (`tests/pdf_ink.rs`)
- [x] Files under 250 lines; no inherent impl block (`scripts/check.sh`)

## Design Notes
- Write mode is a toggle. While it is on, the drag that selects words is off, so the two gestures never compete. Outside it,
  the viewer behaves as before.
- Pen and mouse both arrive as pointer events; touch handling is left to STORY-0266.
- Strokes are drawn with the existing paint helpers in `crates/studyfrog-ui/src/view/pdf_paint.rs`; no allocation per frame
  beyond the stroke being drawn (P7). Measure the paint time of a page with 200 strokes before calling the story done.
- Strokes are not written into the PDF and are not part of "Write my highlights and notes" (TASK-0115). That is deliberate.
- Module split by responsibility (types, file I/O, input, paint), so no file needs "and" in its description (P6).

## Dependencies
- STORY-0263 (stroke format and per-page limits).
- EPIC-022 viewer (`crates/studyfrog-ui/src/view/pdf_page.rs`).

## Open Questions
- None for this story. Pen pressure and the touch hardware are open in STORY-0263 and are not decided here.
