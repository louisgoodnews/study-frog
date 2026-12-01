---
id: STORY-0267
type: story
title: "Convert handwriting to a reviewed Markdown note"
status: backlog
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
- [ ] Nothing saved until Save; Cancel leaves strokes unchanged
- [ ] Save creates a note with the `source` key; item page and viewer show the link
- [ ] Output parses in the md crate
- [ ] German and English sample set meets the error threshold from the research note
- [ ] No network call (networking-disabled test)
- [ ] Off the UI thread; 200-stroke page within the recorded per-page budget
- [ ] Write failure keeps the draft; empty page says so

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
