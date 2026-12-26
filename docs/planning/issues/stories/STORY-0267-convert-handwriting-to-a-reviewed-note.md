---
id: STORY-0267
type: story
title: "Convert handwriting to a reviewed Markdown note"
status: in-progress
resolution: null
priority: high
epic: EPIC-084
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [1c083c66, 688ce1f2, 7c522174, cd3db476]
pull_requests: []
labels: [m14, pdf, md, slm, ui, in-review]
estimate: 8
created: 2026-12-01
updated: 2026-12-25
---

# STORY-0267: Convert handwriting to a reviewed Markdown note

## User story

- A convert action on the page and on a stroke selection. It collects the strokes into the recogniser's input form (points
  in page coordinates, grouped by stroke).
- Local recognition runs on a worker thread and returns text; the review dialog shows it as Markdown and lets the user
  edit it.
- Save writes a note through the service layer into a stack the user picks, with `source: "path.pdf#page=N"` in the front
  matter and the recogniser's name recorded.
- The recogniser is chosen in STORY-0263. Its trait, if any, follows P5 with free-function implementations.

## Acceptance criteria

- [x] Convert on a page or a selection opens a review dialog with editable Markdown (`studyfrog-ui/tests/pdf_review/`, `studyfrog-ui/tests/pdf_ink_selection.rs`)
- [x] Nothing saved until Save; Cancel leaves strokes unchanged (`studyfrog-ui/tests/pdf_review.rs`, `cancel_writes_nothing_and_leaves_the_strokes_unchanged`)
- [x] Save creates a note with the `source` key; item page and viewer show the link (`studyfrog-ui/tests/pdf_ink_selection.rs`, `studyfrog-ui/tests/pdf_ink_source_item.rs`)
- [x] Output parses in the md crate (`studyfrog-service/tests/pdf_ink_note_parse.rs`)
- [ ] German and English sample set meets the error threshold from the research note (awaits external TrOCR weights in `%LOCALAPPDATA%\studyfrog\models` and the 6-writer handwriting scans per `DEC-0099`)
- [x] No network call (networking-disabled test): the convert and save tests pass under `unshare -rn` (`studyfrog-service/tests/pdf_ink_note.rs`, `studyfrog-ui/tests/pdf_review.rs`); the step has no recogniser and no network code
- [ ] Off the UI thread; 200-stroke page within the recorded per-page budget (worker thread, `pdf_ink_selection.rs` 200-stroke UI paint, and `pdf_recognise_bench` with `FastRecogniser` pass on `LODEGO_PROPT-IT`; real TrOCR inference latency awaits external weights in `%LOCALAPPDATA%\studyfrog\models`)
- [x] Write failure keeps the draft; empty page says so (`pdf_ink_note.rs` and `pdf_review.rs` tests: a blocked temporary file gives an error and the text stays; a page without ink is refused)

### Open criteria (2026-12-24)
- Criteria 1, 3, and 4 are now verified by `studyfrog-ui/tests/pdf_ink_selection.rs`, `studyfrog-ui/tests/pdf_ink_source_item.rs`, and `studyfrog-service/tests/pdf_ink_note_parse.rs`.
- 5 (error threshold on German and English sample set): stays **unchecked**; external TrOCR weights (`%LOCALAPPDATA%\studyfrog\models` absent) and the 6-writer German/English handwriting sample scans (`DEC-0099`) are not present on this machine and await the owner.
- 7 (200-stroke page within the recorded per-page budget): stays **unchecked**; `pdf_recognise_bench` measured pipeline overhead (`collect=272.7 us`, `convert=159.6 us`, `chars=159`) with `FastRecogniser` against `DEC-0099`'s 60 s budget, but real TrOCR inference time on a 200-stroke page awaits external model weights from the owner.

## Resolution

Open.

## Notes

### Context

This is the core of EPIC-084: handwritten notes become Markdown notes that the vault can search, link and rehearse. The
note must be linked to the page it came from. TASK-0117 already writes PDF text into notes with a `source` key, so this
story reuses that key and the item page and viewer code that read it.

### Review status (2026-12-02)

Step 1 (review screen, manual text entry, Save and Cancel) is committed and gated (688ce1f2, merged). Criteria 2, 6 and 8 are verified. Criteria 1, 3, 4, 5 and 7 are open: they need the recognition step (DEC-0012 step 2, owner samples) and the error threshold that the research note does not contain. The story is in review, so it holds no WIP slot until those decisions exist.

### Step 2 review (2026-12-18)

Step 2 (recognition) is blocked: no handwriting model is cached or in the repository, no German or English sample set exists, and
the research note has no error threshold. The owner decides these (DEC-0049; DEC-0080 is accepted with a change, 2026-12-21); no recogniser code or dependency was added.
Criteria 1 (selection) and 3 (item-page check) are buildable without a model and remain open. Status stays in-progress.

### Step 2 build (2026-12-20, AGT-214, DEC-0092)

The recogniser pipeline is written, not built or run (DEC-0087: no cargo, no gate). Nothing is measured and no model is downloaded.

- Boundary: `Recogniser` (one line in, text out) in `studyfrog-config`; the conversion joins the recognised lines in `studyfrog-service` (`pdf_recognise.rs`). Selection and page inputs share one form (`collect_selection`, `collect_page`).
- First implementation: TrOCR through candle in `studyfrog-candle` (`trocr.rs`, `trocr/`), reading the Hugging Face layout. It opens only after the gate: the three files exist and the weights' SHA-256 equals the approved hash. With no folder or no approved hash it refuses, and manual entry stays the path (DEC-0049 option 7).
- Open for the owner: the model folder and the approved SHA-256 (configuration, no settings key yet; the download needs the owner's click, DEC-0090); the line-gap factor, pen radius and image stretch (placeholders, unmeasured); the recogniser name in the note's front matter; the UI wiring of Convert, the worker thread and the catalogue texts for the refusal reasons (criteria 1, 3, 4, 5, 7 stay open).
- Tests written, not run: `studyfrog-config/tests/pdf_recognise.rs`, `studyfrog-service/tests/pdf_recognise.rs`, `studyfrog-candle/tests/trocr_gate.rs`.

### Design Notes

- The note format is the md crate's; this story adds no new front matter key except the recogniser name, which goes in the
  note's front matter as plain text. The md crate owns the format (EPIC-084 design notes).
- The review step is required: recognised text is never saved without a person reading it, because recognition errors look
  like the learner's own words.
- Nesting and file size follow P4 and P6: the convert flow is split into collect, recognise, review and save helpers.
- Whether the handwriting image is kept beside the text is open (below); the first version saves text only.

### Dependencies

- STORY-0263 (local recogniser and its threshold and per-page budget).
- STORY-0264 (strokes to convert).
- TASK-0117 (note `source` key, already in `docs/specs/pdf.md`).

### Open Questions

- Should the converted note keep the handwriting image beside the text? Options: text only (first version); an image
  embedded in the note (readable, larger file, must be stored in the vault); an image in a sidecar linked from the note.

## Proposed resolution for Open Question (2026-12-25)

- **Text only in v1:** Keep the converted note as Markdown text with `source: "path.pdf#page=N"` pointing back to the PDF page and its strokes in `name.pdf.ink.toml`. This avoids duplicating raster images inside the vault and keeps backups small.

## Progress (2026-12-26, WSL 2 Ubuntu)

- `cargo test -p studyfrog-candle --test trocr_gate --test trocr_verify`: **7 passed, 0 failed** (`trocr_gate` 2/2 in `0.00s`, `trocr_verify` 5/5 in `0.05s`).
- Verified `%LOCALAPPDATA%\studyfrog\models` does not exist on `LODEGO_PROPT-IT`; real TrOCR weights and 6-writer German/English samples remain external inputs.
  Owner to decide.
- Decided: yes, for v1. The review dialog is the only entry point (DEC-0129, see STORY-0263).

## Progress (2026-12-24, `LODEGO_PROPT-IT`)

- Delivered and verified on Windows 11 (`LODEGO_PROPT-IT`):
  - `studyfrog-ui/tests/pdf_ink_selection.rs`: marquee stroke selection, `Convert selection` with `FakeRec` (`TestTrOCR`), `recogniser` front-matter metadata, `source: "bio/three.pdf#page=2"`, viewer `sourced` list, and 200-stroke UI painting.
  - `studyfrog-ui/tests/pdf_ink_source_item.rs`: saved handwriting note displays `"Open source (bio/three.pdf, page 2)"` in the item editor and navigates back to PDF page 2.
  - `studyfrog-service/tests/pdf_ink_note_parse.rs`: saved handwriting note and `recogniser` front-matter round-trip cleanly through `studyfrog-md`.
  - `studyfrog-candle/tests/trocr_gate.rs`: verifies single-read SHA-256 verification and the Windows `DEC-0103` always-rehash rule (no change-time fingerprint on Windows).
  - `studyfrog-service/tests/pdf_recognise_bench.rs` (`--release`): 200-stroke 20-line page collection/conversion measured `collect=272.7 us`, `convert=159.6 us`, `chars=159` (`FastRecogniser`, vs 60 s `DEC-0099` budget; `docs/hardware-profile-windows-ref.md`).
- Awaiting owner hardware/weights: external TrOCR weights (`%LOCALAPPDATA%\studyfrog\models` does not exist on this machine) and the 6-writer German/English handwriting scans (`DEC-0099`), so criteria 5 and 7 stay unchecked.
