# Handwriting recognition options and the stroke format: comparison for owner review

Date: 2026-12-20. Status: research, no decision. Story: STORY-0263 (criterion 2 stays open). Agent: AGT-209.
Builds on `docs/research/pdf-ink-and-recognition.md` (sections 3, 4 and 10) and DEC-0012, DEC-0018, DEC-0049 and ADR 0018.
This note adds the sources the earlier pass did not confirm, and the German candidate it missed.

## 1. Provenance and limits

- **Nothing was measured.** No model was downloaded, no CPU time or memory figure was taken, and no German or English
  handwriting sample was run. Every speed figure below is **unmeasured**.
- **Published figures** are the model authors' own numbers on their own test sets. They are cited, not checked.
- Facts marked **(search summary)** came from a search result snippet and the page itself was not opened.
- Facts marked **unverified** were not confirmed on a primary page.
- Size estimates are computed from the published parameter count at 4 bytes per parameter (F32), not from a file listing.
- The reference machine is the one in `docs/benchmarks/reference-1.0.0/machine.txt` (Intel Core i5-10210U, no pen or touch).

## 2. Stroke format

The stroke format is settled and is not re-opened here. DEC-0049 (accepted 2026-12-07) chose a separate sidecar
`name.pdf.ink.toml`. The built schema is in `docs/research/pdf-ink-and-recognition.md` section 10, and the code is in
`crates/studyfrog-config/src/pdf_ink.rs`. The points are in points from the top left of the page, with `pointer` (`mouse`,
`touch`, `pen`) and an optional time in milliseconds.

What this note adds to the stroke question is the recogniser's input:

- A **stroke recogniser** (ML Kit, Windows Ink, MyScript) reads the point lists directly.
- An **image recogniser** (TrOCR, Kraken, Tesseract, PP-OCR) needs the strokes rasterised to a line image first. The
  rasterised image is produced by our code, and its resolution is a choice that changes quality and time.
- Every image recogniser on the list works on **single text lines** or needs **line segmentation** first (see section 4).
  So the stroke sidecar's page structure is not enough: conversion needs a line-grouping step, which is not built and is
  not in any source read here. This is the main build cost that the stroke format does not remove.

P10 verdict for the stroke format: **build** (already built). P10 verdict for recognition: **buy**; our code only rasterises
strokes, groups them into lines and shows the review dialog.

## 3. Options

Each option gives what it is, licence, size and runtime, languages, platforms, published accuracy and what must be built.
Sizes are from the parameter count (F32) and are not measured downloads.

### 3.1 TrOCR base handwritten (`microsoft/trocr-base-handwritten`)

- **What:** vision encoder-decoder, one text line per image. Fine-tuned on IAM (English handwriting).
- **Licence:** MIT. Source: https://huggingface.co/microsoft/trocr-base-handwritten (opened).
- **Size and runtime:** about 0.3 B parameters, about 1.2 GB as F32 (computed). Runs locally on CPU through candle or PyTorch.
- **Languages:** English only. The card names IAM and no German data.
- **Accuracy:** the card gives **no figure**. A secondary figure for the large English model was seen in search, but it is unverified and English only.
- **Platforms:** candle is pure Rust and runs on Linux and Windows (candle's own platform support, not checked on this pass).
- **Rust integration:** candle 0.11 is already in the tree (`Cargo.toml` lines 83 to 85). The candle example
  `candle-examples/examples/trocr/main.rs` maps `--which base` to `microsoft/trocr-base-handwritten` at revision
  `refs/pr/3`, and `--which large` to `microsoft/trocr-large-handwritten` at `refs/pr/6`
  (https://github.com/huggingface/candle/blob/main/candle-examples/examples/trocr/main.rs, opened). **Both use a pull-request
  revision, not `main`.** Our build would have to pin a revision and record its SHA-256, as STORY-0262 did.
  The decoder loop runs up to 1000 tokens and sets no temperature (argmax behaviour unverified).
- **What must be built:** a model loader with a pinned revision and hash; line segmentation (rasterised strokes to lines);
  a worker thread for decoding (P5); a per-page time budget test.

### 3.2 TrOCR large handwritten, German fine-tune (`fhswf/TrOCR_german_handwritten`)

- **What:** TrOCR-large (base `microsoft/trocr-large-handwritten`) fine-tuned on the dataset `fhswf/german_handwriting`.
  The only German handwriting TrOCR found.
- **Source:** https://huggingface.co/fhswf/TrOCR_german_handwritten (opened).
- **Licence:** `afl-3.0` (Academic Free License 3.0) on the model card. The **training dataset's licence and size are not stated**,
  and the card's "Developed by" field reads "[More Information Needed]".
- **Size and runtime:** about 0.6 B parameters, about 2.4 GB as F32 (computed). CPU decoding cost is the main risk.
- **Languages:** German handwriting. Single text-line images; the card lists no other limitation.
- **Published accuracy:** **CER 4.1 %, WER 17.5 %, Levenshtein 1.85**, self-reported on the card. **The test split is not named**, so
  the figure cannot be checked against the 8 % CER threshold in DEC-0018 without a sample set.
- **Rust integration:** same architecture as 3.1, so the candle example's model code is the likely path. Loading this repository
  is **unverified**: the example maps only Microsoft repositories, and its `image_processor.rs` was not read.
- **What must be built:** the same as 3.1, plus a licence decision on `afl-3.0` and on the unknown dataset licence (owner, section 6).

### 3.3 PP-OCR (PaddleOCR)

- **What:** Baidu's OCR pipeline. Detection and recognition models; the handwriting target is stated as Simplified Chinese,
  Traditional Chinese, English and Japanese (PaddleOCR docs, cited in search summary).
- **Licence:** PaddleOCR framework Apache-2.0; the official PP-OCRv5 server recogniser card lists Apache-2.0
  (https://huggingface.co/PaddlePaddle/PP-OCRv5_server_rec/blob/main/README.md, search summary). Covers English and Chinese.
- **German:** no official German handwriting model. A third-party ONNX conversion lists German among 18 Latin-script languages,
  tagged Apache-2.0 (https://huggingface.co/monkt/paddleocr-onnx, search summary; not opened; handwriting training **unverified**).
  A 2026 Zenodo record describes a multilingual handwritten and printed model with German sources; its **licence is not seen**
  (https://zenodo.org/records/21788405, search summary).
- **Runtime:** the official pipeline is Python and PaddlePaddle. The ONNX conversions run through an ONNX runtime, which is a second
  runtime (needs an ADR under P9 if it is C/C++ behind FFI).
- **Published accuracy:** none for German handwriting found. One search summary reports 76 to 84 % CER on handwriting for a
  Cyrillic recogniser (**unverified**, not German).
- **What must be built:** an ONNX or Paddle runtime decision, an ADR for it, a German handwriting evaluation, and a licence check
  of any German weights.

### 3.4 Kraken

- **What:** OCR and HTR system, Python, aimed at historical and non-Latin material. Includes layout analysis and segmentation.
  Source: https://github.com/mittagessen/kraken (opened).
- **Licence:** Apache-2.0 (repository).
- **Runtime:** Python 3.10 to 3.13. Not Rust. Using it means a Python sidecar process or a binding, both of which need an ADR (P9 and the
  process boundary).
- **Languages and models:** the page names only a printed French model and a printed Latin-style model. **No German handwriting model
  is named.** A public model repository exists but was not browsed.
- **Accuracy:** none given on the page.
- **Input:** segmentation (`segment -bl`) then OCR, so it has the line-grouping step built in. This is useful, but the runtime cost
  is the issue.
- **What must be built:** a Python runtime and an ADR; a German handwriting model (none confirmed) or training data; an evaluation.

### 3.5 ocrs

- **What:** Rust OCR; models trained in PyTorch, exported to ONNX, run on the RTen engine. Source: https://github.com/robertknight/ocrs (opened).
- **Licence:** Apache-2.0 and MIT.
- **Languages:** Latin alphabet only (the README says English as the example); more languages "planned". Handwriting **not mentioned**.
- **Accuracy:** none. The README says to "expect more errors than commercial OCR engines".
- **Rust:** a library crate exists; whether RTen is pure Rust was not confirmed.
- **What must be built:** a handwriting model or training data (none offered); an evaluation on German and English samples. Not
  recommended without evidence of handwriting support.

### 3.6 Tesseract (with `deu_frak`)

- **What:** C/C++ OCR engine. Source: https://github.com/tesseract-ocr/tesseract (Apache-2.0; from the earlier note, opened there).
- **Licence:** Apache-2.0 (engine); Leptonica BSD-2-Clause.
- **German:** the UB Mannheim FAQ says `deu_frak` is a **Tesseract 3 model**, and that the current standard is `frk` and script
  Fraktur models (https://github.com/UB-Mannheim/tesseract/wiki/FAQ, search summary). The tesstrain wiki says the language-specific
  Fraktur models only work with the **legacy recogniser** (https://github.com/tesseract-ocr/tesstrain/wiki/GT4HistOCR, search summary).
- **Handwriting:** no German handwriting model found. The one handwriting study found (arXiv 1003.5886) is not German and gives
  about 87.9 % character accuracy, unverified for our use.
- **Runtime:** C/C++ through FFI. P9 forbids `unsafe` without an ADR; the bindings are `unsafe` at the boundary.
- **What must be built:** an ADR for the FFI boundary; a German handwriting model or training (none exists); an evaluation.
  **Not recommended.**

### 3.7 Google ML Kit Digital Ink Recognition (stroke input)

- **What:** stroke recogniser (point lists in), offline after a model download. Source:
  https://developers.google.com/ml-kit/vision/digital-ink-recognition/base-models (opened).
- **Languages:** the base-models table lists German as `de`, with regional codes `de-AT`, `de-BE`, `de-CH`, `de-DE`, `de-LU` (opened).
  "300+ languages across 25+ writing systems" per the product page (search summary).
- **Size:** about 20 MB per language model, downloaded on demand (Google blog, search summary; the base-models page states no size).
- **Licence:** **not stated** on the pages read. The model licence and redistribution terms are unknown.
- **Platforms:** Android and iOS SDKs. **No desktop SDK or Rust path** was found. It cannot run on Linux or Windows as shipped.
- **Accuracy:** none published that was read.
- **What must be built:** a desktop path does not exist. Would need a licence answer from Google and either a native bridge on Windows
  or a different recogniser on desktop. **Not recommended for the desktop app.**

### 3.8 Windows Ink recognition (constrained handwriting, free-form ink analysis)

- **What:** OS recogniser, stroke input, Windows only. Source: https://learn.microsoft.com/en-gb/windows/uwp/ui-input/convert-ink-to-text
  (opened in the earlier pass; **not re-checked this pass**).
- **Languages:** per installed language pack; the list was on a page not opened.
- **Offline:** recognition uses the installed recogniser, so it runs without a network call; not stated as a guarantee on the page read.
- **Licence:** part of Windows.
- **Rust:** only through Windows API bindings, which need `unsafe` at the boundary (P9 needs an ADR).
- **Linux:** not available. The reference machine cannot run it.
- **What must be built:** an ADR; a Windows-only code path; a fallback on Linux. **Not recommended without the owner's platform decision.**

### 3.9 MyScript and other stroke SDKs

- **MyScript iink SDK** (https://myscript.com/ink-recognition-sdk/, from the earlier pass): licence, offline use, German and bindings
  not stated on the page read. Not re-checked this pass. Not recommended on the evidence read.

### 3.10 Cloud recognisers (list only, ADR 0009)

From the earlier pass (`docs/research/pdf-ink-and-recognition.md` section 5), not re-checked:

- **Azure AI Vision Read**: German handwriting listed (https://learn.microsoft.com/en-us/azure/ai-services/computer-vision/overview-ocr).
- **Google Cloud Vision handwriting**: German not listed; EU endpoint; no retention statement on the page (https://docs.cloud.google.com/vision/docs/handwriting).

Both send the image. They must meet ADR 0009 (consent, named provider, timeout, no silent retry, keys outside the vault) before any
use. No choice is made here.

## 4. Comparison table

"Unmeasured" means no CPU time or accuracy from our own run exists. "Published" means the model author's figure, cited.

| Option | Local | Licence | German | English | Published accuracy | Rust path | Linux and Windows | Size (F32, computed) |
|---|---|---|---|---|---|---|---|---|
| 3.1 TrOCR base handwritten | Yes | MIT | No (IAM only) | Yes | None on card | candle, in tree; pinned to PR revision | Yes (candle) | ~1.2 GB |
| 3.2 TrOCR large, German fine-tune | Yes | afl-3.0 (data licence unknown) | **Yes** | No | CER 4.1 %, WER 17.5 %, self-reported, split unnamed | candle, loader unverified | Yes (candle) | ~2.4 GB |
| 3.3 PP-OCR | Yes | Apache-2.0 (framework) | Community only | Yes | None for German | Paddle or ONNX; second runtime | Depends on runtime | not checked |
| 3.4 Kraken | Yes | Apache-2.0 | None named | Not stated | None | Python only | Yes (Python) | not checked |
| 3.5 ocrs | Yes | Apache-2.0 and MIT | No (Latin, handwriting not stated) | Yes | None | Rust crate | Yes | not checked |
| 3.6 Tesseract | Yes | Apache-2.0 | No handwriting model; `deu_frak` is legacy print | Yes | None for handwriting | FFI (P9) | Yes | not checked |
| 3.7 ML Kit ink | On device (mobile) | Not stated | Yes (`de`) | Yes | None read | No desktop path | **No desktop** | ~20 MB per language |
| 3.8 Windows Ink | OS | Part of Windows | Via language pack | Via language pack | None read | FFI (P9) | **Windows only** | OS |
| Cloud (3.10) | No | Commercial | Azure: yes; Google: no | Yes | Not read | HTTP | Yes | n/a |

Stroke input and line input are not comparable directly. Recognisers with line input need the line grouping step (section 2).

## 5. Recommendation

1. **Measure one local candidate, the German fine-tune (3.2), and keep the English base model (3.1) only as a control.** It is the only
   German handwriting model found, its published CER (4.1 %) is below the DEC-0018 bar (8 %), and its candle path is the one the
   repository already prepares. Its published figure is self-reported on an unnamed split, so it is a reason to measure, not a result.
2. **Keep manual text entry (DEC-0049 option 7) as the first-release fallback** if 3.2 fails the German threshold on owner samples
   or misses the per-page budget on the reference machine, which has no GPU. ML Kit, Windows Ink, Kraken, Tesseract and ocrs are not
   recommended without an ADR or a new platform decision.

## 6. Open questions only the owner can answer

1. **Licence:** is `afl-3.0` acceptable for a model we would ship or download on the user's behalf? The dataset `fhswf/german_handwriting`
   has no stated licence, so is its use acceptable?
2. **Model size:** is a download of about 2.4 GB (3.2) acceptable on the user's machine, or only the base model (3.1, English only), or
   none (manual entry)?
3. **Pinned revision:** the candle example uses a pull-request revision for the Microsoft models. May we pin the German repository to a
   commit we choose, with its SHA-256 recorded (as STORY-0262 did)?
4. **Samples:** will the owner, and the three writers in DEC-0018, provide the German and English sample set, ideally on touch hardware?
   Without it no figure in this note is confirmed for our use.
5. **Per-page budget:** is 3 s of CPU per page on the reference machine acceptable (a placeholder from DEC-0018), and is the reference
   machine the right one for this budget?
6. **Platform:** must Windows Ink or ML Kit be used on any platform? If not, the answer is no for both.
7. **Runtime boundary:** may a second runtime (Python for Kraken, ONNX for PP-OCR) be added, with an ADR, or must every recogniser run
   through candle?
8. **Cloud:** is any cloud recogniser offered in the first release (STORY-0268), and does a localhost model server count as cloud?
9. **Earlier open questions (unchanged, not decided here):** touch hardware first; pen pressure stored or ignored; finger writes or only
   pen (DEC-0049, `docs/research/pdf-ink-and-recognition.md` section 7).

## 7. Sources

- TrOCR base handwritten card, MIT, IAM, 0.3 B: https://huggingface.co/microsoft/trocr-base-handwritten (opened)
- TrOCR German fine-tune card, afl-3.0, CER 4.1 %, WER 17.5 %: https://huggingface.co/fhswf/TrOCR_german_handwritten (opened)
- candle TrOCR example, model mapping and revisions: https://github.com/huggingface/candle/blob/main/candle-examples/examples/trocr/main.rs (opened); example readme: https://github.com/huggingface/candle/tree/main/candle-examples/examples/trocr (opened)
- ML Kit digital ink base models, German `de`: https://developers.google.com/ml-kit/vision/digital-ink-recognition/base-models (opened); product page: https://developers.google.com/ml-kit/vision/digital-ink-recognition (search summary)
- ML Kit model size (about 20 MB per language): https://developers.googleblog.com/en/digital-ink-recognition-in-ml-kit (search summary)
- Kraken, Apache-2.0, Python: https://github.com/mittagessen/kraken (opened)
- ocrs, Latin only: https://github.com/robertknight/ocrs (opened)
- Tesseract `deu_frak` legacy status: https://github.com/UB-Mannheim/tesseract/wiki/FAQ (search summary); https://github.com/tesseract-ocr/tesstrain/wiki/GT4HistOCR (search summary)
- PP-OCRv5 model card, Apache-2.0: https://huggingface.co/PaddlePaddle/PP-OCRv5_server_rec/blob/main/README.md (search summary)
- PP-OCR ONNX community conversion with German: https://huggingface.co/monkt/paddleocr-onnx (search summary)
- Multilingual PP-OCR handwriting record, licence not seen: https://zenodo.org/records/21788405 (search summary)
- Windows Ink, MyScript, Google Cloud Vision, Azure Read: see `docs/research/pdf-ink-and-recognition.md` section 4.2 for URLs and their status
- Decisions: `docs/decisions/DEC-0012-handwriting-recognition-approach.md`, `DEC-0018-handwriting-sample-plan-and-error-threshold.md`,
  `DEC-0049-pdf-ink-sidecar-and-recogniser-research.md`; `docs/adr/0018-pdf-ink-sidecar-and-recogniser-boundary.md`
