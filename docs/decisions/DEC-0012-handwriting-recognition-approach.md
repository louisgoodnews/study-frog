# DEC-0012: Handwriting recognition approach for converting ink to a reviewed Markdown note

- **Status:** accepted
- **Date:** 2026-12-02
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0267, STORY-0268, EPIC-084
- **ADR:** ADR 0009

# DEC-0012: Handwriting recognition approach

This is a proposal from a research pass. It does not decide anything. The owner moves it to `accepted`.
No issue file and no `BOARD.md` entry changes with it.

## Context

STORY-0267 converts a page or a stroke selection of PDF ink into editable Markdown. The user reviews the
text and presses Save before anything is written. STORY-0268 adds an opt-in cloud recogniser under ADR 0009.
The question is which recogniser turns the ink into text, and when.

Facts that bound the options:

- The stroke format and its sidecar are in `docs/research/pdf-ink-and-recognition.md` (sections 3 and 4).
  Strokes are point lists, so a stroke recogniser skips rasterising; an image OCR needs a rendered line image.
- No recogniser has a measured CPU time or a German or English accuracy figure. The research note is
  explicit that these are blocking unknowns (its section 6). The "per-page budget" of 3 s is a placeholder.
- `docs/research/pdf-ink-and-recognition.md` does not contain the error threshold that STORY-0267
  acceptance criterion 5 refers to. Without it the criterion cannot be tested as written.
- DEC-0007 (accepted) sets three rules: manual text entry first; a local recogniser such as TrOCR through
  candle, measured on owner samples later; and no OS or FFI recogniser without an ADR.
- P9 forbids `unsafe` workspace-wide. P10 says buy hard general problems, build the rest. Handwriting
  recognition is a hard general problem, so it is bought; the runtime and model are chosen by measurement.
- candle 0.11 is already a workspace dependency (`Cargo.toml` lines 83 to 85).
- The languages that must work are German and English.
- The reference machine is an Intel Core i5-10210U, 8 logical CPUs, Linux, with no pen or touch screen
  (`docs/benchmarks/reference-1.0.0/machine.txt`). Handwriting on the owner's touch hardware cannot be
  measured there.
- ADR 0009 requires consent, a named provider, a timeout, no silent retry and no key in the vault. It is
  written for the vault agent. Applying it to a recogniser is an extension the owner must confirm (EPIC-084).

## Options

Each option lists cost, languages, offline use, measured status, and sources. Claims marked **unverified**
were not confirmed on a primary page in this pass. Claims taken from the research note are marked
"(research note)".

### Option 1: Manual text entry in the review dialog (no recogniser)

- **What it is:** the review dialog opens empty, or with a text field the user fills by typing while looking
  at the strokes. Save and the `source` key work as STORY-0267 describes.
- **Cost:** lowest. No model, no download, no thread for recognition. The review and save path is needed
  anyway, so the work is shared with the other options.
- **Languages:** any language the user can type. German and English both covered.
- **Offline use:** yes.
- **Measured:** not applicable; nothing to measure. It delivers no recognition.
- **Limit:** it does not meet the handwriting-to-text goal of EPIC-084 by itself. It is the fallback every
  other option keeps.
- **Sources:** DEC-0007 Question 3 option (e); EPIC-084 acceptance criterion 2 (repository).

### Option 2: Local recogniser through candle, TrOCR handwritten checkpoint

- **Model:** `microsoft/trocr-base-handwritten`, a Vision Encoder-Decoder that reads one text line from an
  image. Fine-tuned on IAM (English handwriting).
- **Licence:** MIT, as stated on the model card (page metadata; no separate licence text on the page).
  Source: https://huggingface.co/microsoft/trocr-base-handwritten (opened in this pass).
- **Languages:** the card names only IAM and gives no German training data. German coverage is
  **unverified and likely weak**; the card does not claim it. English is the only language the card supports.
- **Input:** single text-line images. The card does not mention full pages. A line segmentation step is
  needed for STORY-0267's page-level convert. Segmentation is not in the repository and is not
  researched here.
- **Accuracy:** the card gives no CER or WER. Unmeasured for German and English.
- **Rust path:** candle is already in the tree. The candle examples folder has a `trocr` example
  (https://github.com/huggingface/candle/tree/main/candle-examples/examples/trocr, opened). Its readme
  points to the **printed** checkpoints (`microsoft/trocr-base-printed`). Whether the example can load the
  handwritten checkpoint through its `--which` option is **unverified**; that must be checked against the
  example's `main.rs`, which was not read in full.
- **Offline use:** yes once the model is downloaded (the download needs a file-integrity record: SHA-256
  and licence, as STORY-0262 did).
- **CPU cost:** unmeasured. Autoregressive decoding on the reference machine is a real risk to the
  3 s per-page placeholder. A 200-stroke page may need many lines, so the cost multiplies.
- **Measured status:** unmeasured on every axis.

### Option 3: Local OCR crate (ocrs, Tesseract)

- **ocrs** (https://github.com/robertknight/ocrs): Apache-2.0 and MIT (repository). Runs models through the
  RTen engine. Latin alphabet; the repository states the target is printed Latin text, and handwriting is
  not mentioned. Pure Rust path not checked. Unmeasured.
- **Tesseract** (https://github.com/tesseract-ocr/tesseract): Apache-2.0; Leptonica BSD-2-Clause; more than
  100 languages per the repository. Handwriting and German not named on the page. It is a C/C++ library,
  so it needs FFI bindings, which P9 forbids without an ADR. Unmeasured.
- **Cost:** ocrs has the simplest Rust path and an unknown handwriting result. Tesseract needs an ADR before
  any code.
- **Offline use:** yes for both.
- **Measured status:** unmeasured on every axis.
- **Verdict in this proposal:** ocrs is a candidate to test only if Option 2 fails the German check.
  Tesseract is not recommended without an ADR.

### Option 4: Cloud service under ADR 0009 (opt-in, STORY-0268)

- **Azure AI Vision Read** (handwriting listed for German and English among eight languages):
  https://learn.microsoft.com/en-us/azure/ai-services/computer-vision/overview-ocr (research note; opened
  there). Sends the image. The v3.2 on-premises container is the only offline form, and the page does not
  recommend v3.2. Retention and data-use terms were not read: **unverified**.
- **Google Cloud Vision handwriting** (https://docs.cloud.google.com/vision/docs/handwriting, research note):
  German not listed on the handwriting page. EU endpoint `eu-vision.googleapis.com`. No retention or
  data-use statement on the page: **consent text cannot state one**.
- **Cost:** per-call pricing not checked in this pass: **unverified**.
- **Offline use:** no, except the Azure v3.2 container.
- **Measured status:** unmeasured. Latency and accuracy not measured.
- **Consent:** ADR 0009 Decision 4 requires a consent screen naming what is sent (stroke points and page
  number, or the rendered image). Whether a localhost model server counts as cloud is an open question in
  STORY-0268.

### Options not shortlisted

- **Google ML Kit Digital Ink Recognition** (https://developers.google.com/ml-kit/vision/digital-ink-recognition):
  offline on iOS and Android only; no desktop Rust path; licence not stated on the page read.
- **MyScript iink SDK** (https://myscript.com/ink-recognition-sdk/): licence, offline use and German not
  stated on the page read.
- **Windows Ink recognition** (https://learn.microsoft.com/en-gb/windows/uwp/ui-input/convert-ink-to-text):
  Windows only; needs FFI, which P9 forbids without an ADR; offline behaviour not stated on the page.

## Decision

Accepted 2026-12-02 as recommended in this record; see Consequences for what it means for the work items.

Recommendation, for the owner to accept or reject:

1. **Step 1, now (STORY-0267, no recogniser):** build the review dialog, Cancel, Save with the `source` key,
   the write-failure path, and the empty-page message, with manual text entry as the only entry. This
   needs no measurement and satisfies the review rule of STORY-0267 from the first release.
2. **Step 2, measure before any choice (no product code):** owner supplies a small German and English
   handwriting sample set, ideally written on the touch hardware. Measure TrOCR handwritten through candle
   on the reference machine under `docs/guides/BENCHMARKING.md`, recording the model SHA-256, the
   licence, CPU time per line and per page, peak memory, and CER per language with the sample count.
   **German is the go or no-go check.** If German CER fails the owner's threshold, Option 2 is rejected
   without further work. Add the threshold to the research note first, since none exists.
3. **Step 3, only if Step 2 passes:** wire the candle recogniser behind the STORY-0267 review dialog (on a
   worker thread, free functions per P5). Segmentation is a separate task. ocrs is tested only if the
   candle option fails on German.
4. **Step 4, cloud (STORY-0268), last:** start only after the owner accepts a recogniser, confirms that ADR
   0009 applies to recognition, and answers the localhost question. Use a named provider from
   `providers.toml`, no new key store, the consent text naming the exact data, a timeout, no silent retry.
   Azure or Google are candidates only after their retention terms are read in full.

Not recommended without a new ADR: Tesseract (FFI), Windows Ink (FFI), any OS recogniser.

## Consequences

- **STORY-0267** can start for Step 1 (review, Save, Cancel, source key, empty-page and write-failure
  messages). Its acceptance criteria 1, 2, 3, 4, 6 and 8 can be tested with manual entry. Criteria 5 (error
  threshold) and 7 (per-page budget, recorded time) must wait for Step 2, and criterion 5 also needs its
  threshold written down first.
- **STORY-0267 Open Question (keep the image beside the text):** left to the owner. Step 1 saves text only,
  which the story already allows as the first version.
- **STORY-0268** must wait. It needs a chosen recogniser (Step 3 or a cloud choice), the owner's answer on
  ADR 0009 for recognition, and the localhost question. It may start only after STORY-0267 has a review
  dialog to hang the cloud option on.
- **EPIC-084** stays open. Its recognition criteria cannot close until Step 2 has measured numbers.
- **Measurement artefacts** from Step 2 go under `docs/benchmarks/`, with the same provenance rules as
  STORY-0262. No product code changes in Step 2.
- **Budget placeholder** (3 s per page) and the **error threshold** are not decided here; both need owner
  confirmation.

## Unverified and open in this proposal

- TrOCR's German accuracy: no source found; the card names no German data.
- Whether the candle `trocr` example loads the handwritten checkpoint: the example readme names only the
  printed checkpoints; `main.rs` not read in full.
- Line segmentation for full pages: no source read.
- Azure and Google retention terms and per-call prices: not read in full.
- ocrs handwriting support: not stated by its repository.
- Tesseract German model: not stated on its page.
- ML Kit, MyScript and Windows Ink licence and offline terms: not stated on the pages read.
