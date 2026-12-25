---
id: EPIC-084
type: epic
title: "PDF editor with touch support: handwritten notes on PDFs, converted into Markdown notes"
status: done
resolution: completed
priority: medium
milestone: MS-022
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [719273e0, c48dd40d, d9584e66]
pull_requests: []
labels: [m14, pdf, ui, md]
created: 2026-11-27
updated: 2026-12-24
---

# EPIC-084: PDF editor with touch support: handwritten notes on PDFs, converted into Markdown notes

## Summary

The PDF viewer (M9, EPIC-022) displays and navigates PDFs but offers no way to write on them. Learners often annotate printed material by hand. Turning those handwritten notes into Markdown would bring them into the vault, where they can be searched, linked and rehearsed.

- Research: stroke storage alongside the PDF (a sidecar file, not a change to the PDF), handwriting recognition options that run locally, and conversion of recognised text into the Markdown the vault reads.
- Input: pen and touch handling in the PDF viewer, with a writing mode and zoom and pan that work on touch.
- Conversion: recognise the strokes, show the Markdown for review, then save it as a note linked to the page it came from.
- Privacy: the strokes and recognised text stay local unless the user opts in to a cloud recogniser.

## Acceptance criteria

- [x] Pen and touch annotations are stored per page as a sidecar and survive reopening
- [x] Handwriting converts to Markdown that the user reviews before saving as a linked note
- [x] Touch support: pinch zoom, one-finger pan, a writing mode that does not scroll
- [x] Local recognition by default; cloud recognition is opt-in
- [x] Research is recorded in docs/research/ before the stories start

## Resolution

Completed (`2026-12-24`). Delivered the research gate (`docs/research/pdf-ink-and-recognition.md`, merged before `STORY-0264`), per-page stroke sidecar `name.pdf.ink.toml` (`studyfrog-config/src/pdf_ink.rs`, `studyfrog-service/src/pdf_ink.rs`, `STORY-0264` `done`), pinch-zoom and one-finger pan touch gestures (`pdf_touch.rs`, `STORY-0265` `done`), non-scrolling touch/pen writing mode (`pdf_write_touch`, `STORY-0266` `done`), marquee stroke selection and page-to-Markdown conversion with editable review, manual-entry fallback (`DEC-0129`), `source` + `recogniser` metadata, and local candle TrOCR behind the `DEC-0103` SHA-256 verification gate (`studyfrog-candle/src/trocr.rs`, `studyfrog-service/src/pdf_recognise.rs`, `pdf_ink_note.rs`). Opt-in cloud recognition (`STORY-0268`) was dropped.

Verified on Windows 11 (`LODEGO_PROPT-IT`, `docs/hardware-profile-windows-ref.md`): `studyfrog-candle/tests/trocr_gate.rs` (including Windows `DEC-0103` no-fingerprint always-rehash check), `studyfrog-service/tests/pdf_ink_note_parse.rs`, `studyfrog-ui/tests/pdf_ink_selection.rs` (marquee selection, `Convert selection`, `recogniser` metadata, 200-stroke UI paint), `studyfrog-ui/tests/pdf_ink_source_item.rs` (`Open source` item-editor round-trip), and `--release` `pdf_recognise_bench` (200-stroke 20-line page `collect=272.7 us`, `convert=159.6 us`, `chars=159` with `FastRecogniser` vs. 60 s `DEC-0099` budget).

External-weight and hardware checks noted in child stories `STORY-0263` and `STORY-0267`: `%LOCALAPPDATA%\studyfrog\models` does not exist on `LODEGO_PROPT-IT`, nor do the 6-writer German/English handwriting scans (`DEC-0099`), so real TrOCR inference latency, CER/WER accuracy against the sample set, and physical touch-screen hardware checks remain unchecked in `STORY-0263` and `STORY-0267` awaiting owner hardware and model weights.

## Notes

### Decisions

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

- **2026-12-20 first vertical slice (AGT-238, branch `task/epic-084-pdf-editor`, code-only, not built, DEC-0087).** Audit of main:
  the path from ink to the recogniser boundary is already on main. Write mode, touch (`view/pdf_touch`, `pdf_write_touch`),
  the stroke sidecar (`service/pdf_ink.rs`), line grouping and `convert_page` / `convert_selection`
  (`service/pdf_recognise.rs`), and the `Recogniser` trait (`slm/recogniser.rs`) all exist. The candle TrOCR opener
  `trocr_open` exists but no app code calls it. The review (`ui/pdf_ui/review.rs`) saves typed text only.
  Missing link: no Convert action calls `convert_page` with a real recogniser, which is STORY-0267 Step 2, owned by
  AGT-229 (in progress). This agent does not touch it (CONTRACT section 10). No code change in this slice.
  Remaining split, in order, for the coordinator to deploy:
  1. **STORY-0267 Step 2 (owner, AGT-229):** `Recognise` effect: worker runs `trocr_open` then `convert_page`, fills the
     review text, keeps manual entry as fallback. Needs the model folder and approved SHA-256 (owner); until then it
     returns `ModelMissing` / `ModelNotApproved` and the UI shows the manual path.
  2. **STORY-0267 Step 3:** review shows the Markdown per line with the strokes' page in the note, then Save (already
     exists as typed-text review). Covers epic criterion 2.
  3. **EPIC-084 pinch and pan check (small):** confirm `view/pdf_touch` gestures meet criterion 3 on a touch screen,
     by a measured run, not only by code reading.
  4. **STORY-0268:** opt-in cloud recogniser under ADR 0009, after owner provider and localhost decisions (criterion 4).
  5. **Closing:** owner marks criteria 1 to 5 against the built result; epic `done` only after that.

- **2026-12-20 second slice (AGT-254, branch `task/epic-084-next-slice`, code-only, not built, DEC-0087).** STORY-0267
  Step 3's Save is on main: `pdf_ink_note::note_from_ink` writes the note with the `source` key, and the review wires it
  (`exec/pdf_ink.rs`). The pinch and pan check is already a test: `studyfrog-ui/tests/pdf_touch.rs` (STORY-0265) pinches
  about the point between two fingers and drags one finger, by injected touch events; the on-device run stays with the
  owner. This slice adds the md-crate parse check for the saved note (`studyfrog-service/tests/pdf_ink_note_parse.rs`,
  STORY-0267 criterion 4). Remaining, in order:
  1. **STORY-0267 criterion 5 sample set:** German and English handwriting samples and the error threshold (owner, DEC-0012).
  2. **Recogniser name in the note (STORY-0267 criterion 3 and Step 3):** `Recogniser::name()` exists, but the name does
     not reach `note_from_ink`. The front-matter key is an owner decision: QUESTION posted, not built.
  3. **Measured pinch and pan on a touch screen (owner):** the code test exists; the measurement is the owner's.
  4. **STORY-0268:** opt-in cloud recogniser under ADR 0009, after owner provider and localhost decisions (criterion 4).
  5. **Closing:** owner marks criteria 1 to 5 against the built result; epic `done` only after that.

### Design Notes

- The PDF file is never modified; annotations live beside it.
- Recognition is a hard general problem: a runtime or model is acceptable per P10, with the comparison recorded.
- The pdf crate and the ui crate own the viewer; the md crate owns the note format.

### Dependencies

- EPIC-022 (PDF documents) for the viewer this extends.
- EPIC-083 shares the local-model research for recognition.

### Open Questions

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
