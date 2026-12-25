---
id: STORY-0263
type: story
title: "Research: stroke format and handwriting recognition options"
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
commits: [92c33005, bfe1138d]
pull_requests: []
labels: [m14, docs, pdf, slm, in-review]
estimate: 3
created: 2026-12-01
updated: 2026-12-25
---

# STORY-0263: Research: stroke format and handwriting recognition options

## User story

- Read `docs/specs/pdf.md` (highlights and notes, TASK-0114) and `crates/studyfrog-config/src/pdf_marks.rs`, and decide
  whether strokes go in a new sidecar (`name.pdf.ink.toml`, proposed) or as a new kind in the marks file. Record the schema
  with a worked example and the size limits.
- Survey local handwriting recognition: open runtimes and models that run on CPU, their licences, whether they can be
  called from Rust without `unsafe` in our crates (P9), and their accuracy on a small German and English handwriting set.
  Measure CPU time per page on the reference machine with the rules in `docs/guides/BENCHMARKING.md`.
- Survey the cloud options as a list only, with the rules of ADR 0009 (consent, timeout, no silent retry) that any of them
  must meet.
- Write the P10 comparison (own code against crate) for the stroke format and the recogniser.
- Record the open hardware and pen questions from EPIC-084 as unresolved; do not decide them in this note.

## Acceptance criteria

- [x] `docs/research/pdf-ink-and-recognition.md` names the stroke sidecar: file name, schema, coordinate space, limits and the reason for a separate file
- [ ] Recognition options are compared on local operation, licence, Rust integration, CPU time on the reference machine and German and English accuracy, each figure sourced (open, see Review status)
- [x] One local approach is chosen with reasons, or the blocking unknowns are listed with the story they block
- [x] Cloud options are listed against ADR 0009, without a choice
- [x] The P10 comparison is recorded for the recogniser and the stroke format
- [x] Merged to main before any other EPIC-084 story leaves backlog (met: `docs/research/pdf-ink-and-recognition.md` is on main via commit 92c33005, 2026-12-01 07:53; STORY-0264 started on its branch at 07a448d4, 14:54, after that)

## Resolution

Open. Criteria 1, 3, 4 and 5 are met (DEC-0049, ADR 0018 proposed, `docs/research/pdf-ink-and-recognition.md` sections 3 to 5 and 10).
Criterion 2 is open: no CPU time or German and English accuracy figure was measured (no model download, no samples in the repository).
It blocks STORY-0267 criteria 1, 3, 4, 5 and 7. The owner questions (touch hardware, pen pressure, first-release fallback, finger input) are in DEC-0049.

## Notes

### Context

EPIC-084 requires research into the PDF stroke format and into local handwriting recognition before its stories start.
No such note exists in `docs/research/` yet. The nearest precedent is `docs/research/voice-local-models-report.md` (EPIC-083),
which found that every model needs measuring on the reference machine (ADR 0014) before a runtime is chosen; STORY-0262
then measured Whisper and found candle too slow for push-to-talk. Handwriting is a different model class, so none of those
numbers carry over.

The existing viewer already keeps user marks beside the PDF in `name.pdf.notes.toml` (TASK-0114, `docs/specs/pdf.md`),
with points in the top-left coordinate space, a 5 000 mark limit and atomic writes. The stroke format should follow that
precedent unless the research finds a reason not to.

### Review status

- **Criterion 2 (open).** The criterion asks for CPU time per page on the reference machine and for accuracy on German and English
  handwriting samples, for each option. EPIC-084 leaves these to this story ("once STORY-0263 has measured options"), so they are
  owed and not waived. They cannot be produced in this review: no handwriting recogniser runs without a model download (TrOCR and the
  other candidates are large files, and no model is cached on the reference machine), and the repository holds no German or English
  handwriting samples; the owner must supply them (`docs/research/pdf-ink-and-recognition.md`, sections 1, 4.3 and 6). The note states
  each figure as unmeasured. The story stays in `review` until these measurements exist.
- **Criterion 6 (met).** The research note is on main (commit 92c33005) before STORY-0264 started on its branch (07a448d4).
  The merge gate of EPIC-084 is therefore satisfied.

### Design Notes

- This is a research story: it changes docs only. Measurements that need a model download go under
  `docs/benchmarks/`, with the model's SHA-256 and licence, as STORY-0262 did.
- The stroke file is part of the vault in the same way as the marks file, so backups include it.
- The chosen recogniser must fit the per-page budget that STORY-0267 will need; the note sets that budget as a number.

### Dependencies

- EPIC-022 (PDF viewer and marks), EPIC-083 and STORY-0262 (speech runtime measurements and method), ADR 0014 and ADR 0009.
- This story gates STORY-0264 to STORY-0268.

### Open Questions

- Which touch hardware must work first: a Windows touch screen, a Wacom-style pen, or finger only? Options: finger only
  (no pressure); a pen through the OS pointer events (pressure if the device reports it); both. Owner to decide.
- Decided: pen pressure is ignored in v1 (DEC-0128, DEC-0007 Q2 (a)). No pressure field is stored in `pdf_ink.rs`.
- Decided: the first release ships with manual text entry in the review dialog (DEC-0129, DEC-0007 Q3 (e), DEC-0090 item 3).
  Conversion stays available when the owner installs the approved model.

## Resolution update (2026-12-21)

Open Questions 2 and 3 are decided (DEC-0128, DEC-0129). Open Question 1 (touch hardware) stays open. Criterion 2 (no CPU or CER measurement exists) stays open, and it still blocks STORY-0267 criteria 1, 3, 4, 5 and 7.

## Proposed resolution for Open Question 1 (2026-12-25)

- **Touch hardware target for v1:** Use standard OS pointer events via `egui` (finger, passive/active pen, mouse, and trackpad) without pressure (`DEC-0128`). This avoids any vendor-specific pen SDK while covering Windows touch screens and Wacom-style pens uniformly.

## Progress (2026-12-24, `LODEGO_PROPT-IT`)

- Verified on Windows 11 (`LODEGO_PROPT-IT`):
  - `studyfrog-candle/tests/trocr_gate.rs`: verifies single-read SHA-256 verification and the Windows `DEC-0103` rule (no change-time fingerprint on Windows, so every Convert re-hashes weights and refuses tampering).
  - `studyfrog-service/tests/pdf_recognise_bench.rs` (`--release`): 200-stroke 20-line page collection and conversion with `FastRecogniser` measured `collect=272.7 us`, `convert=159.6 us`, `chars=159` against `DEC-0099`'s 60 s budget (`docs/hardware-profile-windows-ref.md`).
  - `studyfrog-ui/tests/pdf_ink_selection.rs` and `studyfrog-ui/tests/pdf_ink_source_item.rs`: verify marquee selection, `Convert selection`, `recogniser` front-matter metadata, 200-stroke UI painting, and `Open source (<pdf>, page <N>)` navigation.
- Criterion 2 stays **unchecked**: external TrOCR model weights (`%LOCALAPPDATA%\studyfrog\models` does not exist on this machine) and the 6-writer German/English handwriting scan set (`DEC-0099`) are absent, so real TrOCR CPU latency and CER/WER accuracy await owner weights and handwriting samples.
