---
id: STORY-0263
type: story
title: "Research: stroke format and handwriting recognition options"
status: review
epic: EPIC-084
parents: ['EPIC-084']
estimate: 3
labels: [m14, docs, pdf, slm]
acceptance_criteria:
  - "docs/research/pdf-ink-and-recognition.md names the stroke sidecar: file name, schema, coordinate space (points from the top left, as in the marks file), limits and the reason for a separate file"
  - "Handwriting recognition options are compared on local operation, licence, Rust integration, CPU time on the reference machine (ADR 0014) and accuracy on German and English samples, with the source of each figure"
  - "One approach is chosen for the local recogniser with its reasons, or the file lists the blocking unknowns and which story they block"
  - "The cloud recogniser options are listed against the consent and failure rules of ADR 0009, without choosing one"
  - "The P10 build-or-buy comparison is recorded for the recogniser and for the stroke format"
  - "The file is merged to main before any other EPIC-084 story leaves backlog (the epic's research gate)"
---

## Context
EPIC-084 requires research into the PDF stroke format and into local handwriting recognition before its stories start.
No such note exists in `docs/research/` yet. The nearest precedent is `docs/research/voice-local-models-report.md` (EPIC-083),
which found that every model needs measuring on the reference machine (ADR 0014) before a runtime is chosen; STORY-0262
then measured Whisper and found candle too slow for push-to-talk. Handwriting is a different model class, so none of those
numbers carry over.

The existing viewer already keeps user marks beside the PDF in `name.pdf.notes.toml` (TASK-0114, `docs/specs/pdf.md`),
with points in the top-left coordinate space, a 5 000 mark limit and atomic writes. The stroke format should follow that
precedent unless the research finds a reason not to.

## Description
- Read `docs/specs/pdf.md` (highlights and notes, TASK-0114) and `crates/studyfrog-config/src/pdf_marks.rs`, and decide
  whether strokes go in a new sidecar (`name.pdf.ink.toml`, proposed) or as a new kind in the marks file. Record the schema
  with a worked example and the size limits.
- Survey local handwriting recognition: open runtimes and models that run on CPU, their licences, whether they can be
  called from Rust without `unsafe` in our crates (P9), and their accuracy on a small German and English handwriting set.
  Measure CPU time per page on the reference machine with the rules in `docs/contributing/BENCHMARKING.md`.
- Survey the cloud options as a list only, with the rules of ADR 0009 (consent, timeout, no silent retry) that any of them
  must meet.
- Write the P10 comparison (own code against crate) for the stroke format and the recogniser.
- Record the open hardware and pen questions from EPIC-084 as unresolved; do not decide them in this note.

## Acceptance Criteria
- [x] `docs/research/pdf-ink-and-recognition.md` names the stroke sidecar: file name, schema, coordinate space, limits and the reason for a separate file
- [ ] Recognition options are compared on local operation, licence, Rust integration, CPU time on the reference machine and German and English accuracy, each figure sourced (open, see Review status)
- [x] One local approach is chosen with reasons, or the blocking unknowns are listed with the story they block
- [x] Cloud options are listed against ADR 0009, without a choice
- [x] The P10 comparison is recorded for the recogniser and the stroke format
- [x] Merged to main before any other EPIC-084 story leaves backlog (met: `docs/research/pdf-ink-and-recognition.md` is on main via commit 92c33005, 2026-12-01 07:53; STORY-0264 started on its branch at 07a448d4, 14:54, after that)

## Design Notes
- This is a research story: it changes docs only. Measurements that need a model download go under
  `docs/benchmarks/`, with the model's SHA-256 and licence, as STORY-0262 did.
- The stroke file is part of the vault in the same way as the marks file, so backups include it.
- The chosen recogniser must fit the per-page budget that STORY-0267 will need; the note sets that budget as a number.

## Dependencies
- EPIC-022 (PDF viewer and marks), EPIC-083 and STORY-0262 (speech runtime measurements and method), ADR 0014 and ADR 0009.
- This story gates STORY-0264 to STORY-0268.

## Open Questions
- Which touch hardware must work first: a Windows touch screen, a Wacom-style pen, or finger only? Options: finger only
  (no pressure); a pen through the OS pointer events (pressure if the device reports it); both. Owner to decide.
- Does pen pressure change the stroke width, or is it recorded and ignored? Options: ignore it; store it per point for later
  use; use it for width in the first release. Owner to decide.
- If no local recogniser is good enough on the reference machine, is the first release shipped with conversion off, or with
  a manual text entry in the review dialog? Owner to decide.

## Review status
- **Criterion 2 (open).** The criterion asks for CPU time per page on the reference machine and for accuracy on German and English
  handwriting samples, for each option. EPIC-084 leaves these to this story ("once STORY-0263 has measured options"), so they are
  owed and not waived. They cannot be produced in this review: no handwriting recogniser runs without a model download (TrOCR and the
  other candidates are large files, and no model is cached on the reference machine), and the repository holds no German or English
  handwriting samples; the owner must supply them (`docs/research/pdf-ink-and-recognition.md`, sections 1, 4.3 and 6). The note states
  each figure as unmeasured. The story stays in `review` until these measurements exist.
- **Criterion 6 (met).** The research note is on main (commit 92c33005) before STORY-0264 started on its branch (07a448d4).
  The merge gate of EPIC-084 is therefore satisfied.
