# DEC-0092: The handwriting recogniser is one line in, text out, and the model runs only behind an approved hash

- **Status:** accepted with change (2026-12-21): the re-hash consequence is superseded by DEC-0103; the approved hash and UI wiring are on main (DEC-0094, exec_pdf/recognise.rs).
- **Date:** 2026-12-20
- **Decided by:** the agent (AGT-214), within DEC-0090 and ADR 0018; the owner confirms
- **Items affected:** STORY-0267 (step 2 pipeline), STORY-0263 (criterion 2 stays open), DEC-0090, DEC-0049
- **ADR:** [ADR 0021](../adr/0021-the-recogniser-boundary-lives-in-slm.md) for the layering (the boundary lives in `studyfrog-slm`); ADR 0018 already sets the boundary, and this records the shape the first implementation takes

## Question

How is the recogniser shaped so that the German TrOCR model can be measured later, and so that the app works with no model at all?

## Decision

1. **Trait boundary.** `Recogniser` (in `studyfrog-slm`, `recogniser.rs`) takes one text line and returns its
   text. The collection of strokes into lines (`studyfrog-service`, `pdf_recognise/input.rs` and `pdf_recognise/lines.rs`) and the conversion (`studyfrog-service`, `pdf_recognise.rs`) run each line and join the non-blank texts with newlines.
   Lines, not pages, because TrOCR reads one text line per image.
2. **First implementation.** `studyfrog-candle` (`trocr.rs` and `trocr/`) runs the TrOCR vision encoder-decoder through candle
   on the CPU, with greedy decoding (argmax, end token, 1000-token limit). It reads the Hugging Face layout: `config.json`
   (encoder and decoder sections), `tokenizer.json`, `model.safetensors`.
3. **Gate before any run.** The model opens only when the three files exist and the weights' SHA-256 equals the approved hash in
   `ModelSpec`. With no folder configured, or no approved hash (`sha256: None`), the open is refused and nothing is read. The
   refusal is the fallback: the review dialog's manual text entry (DEC-0049, option 7) works unchanged.
4. **No download.** Nothing in this change fetches the model. The folder and the SHA-256 are values the owner supplies (DEC-0090).
5. **Input.** A line is rasterised to 384 by 384 pixels, the bounding box stretched to fit inside a 16-pixel margin, ink at -1.0
   and paper at 1.0, as the TrOCR processor normalises. Strokes are drawn as discs of a fixed pen radius.
6. **Lines.** Strokes are grouped by their vertical centre: a stroke joins the open line when its centre lies within
   `LINE_GAP_FACTOR` (1.0) times the line's mean stroke height.

## Not decided here (measured or answered later)

- The approved SHA-256 and the model folder: the owner's values, entered as configuration. No settings key is added yet.
- `LINE_GAP_FACTOR`, the pen radius and the stretch are heuristics. They need the owner's samples (DEC-0018) before any figure is claimed.
- Whether the converted note records the recogniser's name in its front matter (the name constant exists, the note writer does not yet use it).
- The UI wiring: the Convert action, the worker thread, the stroke selection and the catalogue texts for the refusal reasons.
  `RecogniseError` carries developer detail only; the UI maps each variant to catalogue text when it is wired.
- Whether the handwriting image is kept beside the note (STORY-0267 open question).

## Layering

The recogniser boundary (`Recogniser`, `RecogniseError`, the input form `InputLine`, `InputStroke`, `InputPoint`) lives in
`studyfrog-slm`, which `studyfrog-candle` already depends on. The TrOCR layout (`ModelSpec`, `TROCR_FILES`, `WEIGHTS_FILE`)
lives in `studyfrog-candle` (`trocr/model.rs`). `studyfrog-candle` no longer depends on `studyfrog-config`, so no edge is added and
`scripts/check-deps.sh` keeps `candle = slm` as on main. Config stays settings-only (ADR 0007). ADR 0001's direction is kept.
The decision and its alternatives are in [DEC-0095](DEC-0095-the-recogniser-boundary-lives-in-slm.md) and
[ADR 0021](../adr/0021-the-recogniser-boundary-lives-in-slm.md).

## Consequences

- The pipeline is written but not built or run (DEC-0087). The gate tests need no model; the conversion tests use a fake recogniser.
- Each convert re-hashes the weights (about 2.4 GB as F32 per the research note). The cost is unmeasured; caching the verified hash is a later change.
- The weights are read into memory, not memory-mapped, because the workspace forbids `unsafe`.
