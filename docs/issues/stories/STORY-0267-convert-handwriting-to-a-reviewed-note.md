---
id: STORY-0267
type: story
title: "Convert handwriting to a reviewed Markdown note"
status: review
epic: EPIC-084
parents: ['EPIC-084']
estimate: 8
labels: [m14, pdf, md, slm, ui]
acceptance_criteria:
  - "Convert on a page (all of its strokes) or on selected strokes runs local recognition and opens a review dialog with the result as editable Markdown"
  - "Nothing is saved until the user presses Save; Cancel saves nothing and leaves the strokes unchanged (test)"
  - "Save creates a note in the chosen stack whose front matter has source 'path.pdf#page=N', the same key that TASK-0117 notes use, so the item page shows Open source and the viewer lists the note (test)"
  - "The recognised Markdown parses in the md crate with no errors (test on the sample set)"
  - "Recognition on a fixed German and English handwriting sample set (in the repository's test fixtures) reaches the error threshold written in docs/research/pdf-ink-and-recognition.md (test)"
  - "No network call is made by this story; the recogniser has no cloud implementation (test with networking disabled)"
  - "Recognition runs off the UI thread and a page of 200 strokes completes within the per-page budget set in the research note; the time is recorded in the story (benchmark)"
  - "A write failure on Save shows a sentence and keeps the draft for another try; a page with no strokes cannot be converted and says so"
---

## Context
This is the core of EPIC-084: handwritten notes become Markdown notes that the vault can search, link and rehearse. The
note must be linked to the page it came from. TASK-0117 already writes PDF text into notes with a `source` key, so this
story reuses that key and the item page and viewer code that read it.

## Description
- A convert action on the page and on a stroke selection. It collects the strokes into the recogniser's input form (points
  in page coordinates, grouped by stroke).
- Local recognition runs on a worker thread and returns text; the review dialog shows it as Markdown and lets the user
  edit it.
- Save writes a note through the service layer into a stack the user picks, with `source: "path.pdf#page=N"` in the front
  matter and the recogniser's name recorded.
- The recogniser is chosen in STORY-0263. Its trait, if any, follows P5 with free-function implementations.

## Acceptance Criteria
- [ ] Convert on a page or a selection opens a review dialog with editable Markdown
- [x] Nothing saved until Save; Cancel leaves strokes unchanged (`studyfrog-ui/tests/pdf_review.rs`, `cancel_writes_nothing_and_leaves_the_strokes_unchanged`)
- [ ] Save creates a note with the `source` key; item page and viewer show the link
- [ ] Output parses in the md crate
- [ ] German and English sample set meets the error threshold from the research note
- [x] No network call (networking-disabled test): the convert and save tests pass under `unshare -rn` (`studyfrog-service/tests/pdf_ink_note.rs`, `studyfrog-ui/tests/pdf_review.rs`); the step has no recogniser and no network code
- [ ] Off the UI thread; 200-stroke page within the recorded per-page budget
- [x] Write failure keeps the draft; empty page says so (`pdf_ink_note.rs` and `pdf_review.rs` tests: a blocked temporary file gives an error and the text stays; a page without ink is refused)

### Open criteria (step 1 progress)
- 1 (selected strokes): only Convert page exists; stroke selection is not built. Open.
- 3 (item page and viewer): the note's `source` key and the viewer's sourced list are tested; the item page's Open source is not tested here. Open.
- 4 (md parse on the sample set): no German and English handwriting sample set is in the fixtures. Open.
- 5 (error threshold): `docs/research/pdf-ink-and-recognition.md` contains no threshold; the value was not invented. Open, per DEC-0012.
- 7 (off-thread, 200 strokes within budget): no recogniser runs, so there is no recognition time to record; the per-page budget is a placeholder. Open.
- Screenshots at 1280x800 (light and dark) were taken with `pdf-review:` and checked by eye; the dialog is a centred window over the viewer.

## Design Notes
- The note format is the md crate's; this story adds no new front matter key except the recogniser name, which goes in the
  note's front matter as plain text. The md crate owns the format (EPIC-084 design notes).
- The review step is required: recognised text is never saved without a person reading it, because recognition errors look
  like the learner's own words.
- Nesting and file size follow P4 and P6: the convert flow is split into collect, recognise, review and save helpers.
- Whether the handwriting image is kept beside the text is open (below); the first version saves text only.

## Dependencies
- STORY-0263 (local recogniser and its threshold and per-page budget).
- STORY-0264 (strokes to convert).
- TASK-0117 (note `source` key, already in `docs/specs/pdf.md`).

## Open Questions
- Should the converted note keep the handwriting image beside the text? Options: text only (first version); an image
  embedded in the note (readable, larger file, must be stored in the vault); an image in a sidecar linked from the note.
  Owner to decide.
- If the research leaves recognition with a manual fallback, is the review dialog the only entry point for the first
  release? Owner to decide with STORY-0263's third question.

## Review status (2026-12-02)
Step 1 (review screen, manual text entry, Save and Cancel) is committed and gated (688ce1f2, merged). Criteria 2, 6 and 8 are verified. Criteria 1, 3, 4, 5 and 7 are open: they need the recognition step (DEC-0012 step 2, owner samples) and the error threshold that the research note does not contain. The story is in review, so it holds no WIP slot until those decisions exist.
