# PDF ink and handwriting recognition: stroke format and recogniser options

Date: 2026-12-01. Status: research for owner review. Story: STORY-0263. Epic: EPIC-084 (research gate for STORY-0264 to STORY-0268).
Scope: (a) how ink written on a PDF page is stored beside the file, and what happens when the file moves or is renamed;
(b) handwriting recognition options, local and cloud; (c) the decisions the owner still has to take.

## 1. Provenance and limits (read first)

- **Nothing is measured.** No CPU time, memory figure or accuracy score was produced, and no model was downloaded. The
  story asks for CPU time on the reference machine and for German and English accuracy. Neither exists, so both are
  blocking unknowns (section 6), not guesses.
- **Claims** carry a URL. A claim marked **unverified** was not confirmed on a primary page: it comes from a search
  summary, a page that did not answer the question, a truncated page, or memory.
- Repository facts are cited by path and line, read from this worktree (branch `research/story-0263-pdf-ink-v2`, from `main` at 0982dbce).
- The **reference machine** is the one named in ADR 0014 and `docs/guides/BENCHMARKING.md`: Intel Core i5-10210U at
  1.60 GHz, 8 logical CPUs, Linux 7.3.5, rustc 1.99.1 (`docs/benchmarks/reference-1.0.0/machine.txt`).
- Section 8 lists every source that was not opened or not confirmed.

## 2. What exists today

| Area | Current state | Source |
|---|---|---|
| User marks beside a PDF | `name.pdf.notes.toml`: highlights and notes, points in points from the top left, 0-based pages in code and 1-based in the file, 5 000 marks, atomic writes | `docs/specs/pdf.md`; `crates/studyfrog-config/src/pdf_marks.rs` (`MAX_MARKS` line 14, limit check line 160) |
| Finding marks after a revision | `relocate` matches a mark by the text it covers, else offers the first page that holds that text | `crates/studyfrog-config/src/pdf_marks.rs` line 234 |
| Renaming a PDF in the app | `rename_pdf` renames the PDF, then moves `name.pdf.notes.toml` with it, then rewrites links | `crates/studyfrog-service/src/pdf_library.rs` lines 107 to 142 |
| Local ML runtime | candle 0.11 (`candle-core`, `candle-nn`, `candle-transformers`) is a workspace dependency | `Cargo.toml` lines 83 to 85 |
| Lint rules | `unsafe` is forbidden workspace-wide (P9); build vs buy is P10 | `docs/rules/studyfrog.md` rows P9 and P10 |

Two facts shape the stroke design. First, the marks file already fixes the coordinate system and the atomic-write rule.
Second, `rename_pdf` moves only the marks file. Ink would need the same step added, or it would be left behind on an in-app rename.
A rename made in a file manager moves nothing, for marks or for ink.

## 3. Stroke storage

### 3.1 Options

| Option | What it is | For | Against |
|---|---|---|---|
| **A. New sidecar `name.pdf.ink.toml`** | Strokes only, own schema, same folder and naming as the marks file | The marks format and its 5 000 limit stay unchanged; the atomic-write, backup and rename code can be reused | Two sidecars per PDF to keep in step |
| B. New kind in `name.pdf.notes.toml` | A `kind = "ink"` mark with a `strokes` array | One file per PDF | Mixes a point-list format into a rectangle format; a stroke-heavy file would strain the 5 000 mark limit and its parser |
| C. PDF `/Ink` annotation written into the PDF | The PDF standard's ink annotation (point arrays) | Other viewers would show it | **Changes the PDF**, which EPIC-084 and `docs/specs/pdf.md` forbid. Its spec (ISO 32000-2) was not opened: **unverified** |
| D. InkML (W3C) | XML ink interchange format | Standardised | InkML does not define a coordinate origin in the part read, so our top-left rule would be written on top of it. Verbose XML for a small local file. Used as a naming reference only |
| E. One SVG per page | Strokes as SVG paths | Renders anywhere | Not a format we can edit or validate; export only |

**Recommendation: A.** It matches the epic's note and `docs/specs/pdf.md`, leaves the PDF alone, and keeps the marks file as it is.
The reuse argument is the strongest one: the marks file already has atomic writes, a limit, a damaged-file report and rename handling.

Sources: InkML, https://www.w3.org/TR/InkML/ (opened: W3C Recommendation, 20 September 2011; the page text is 147 619 characters and
only the first 100 000 were read; the origin was not defined in that part; the rest is **unverified**).

### 3.2 Proposed schema (for STORY-0264 to confirm)

```toml
# notes/cells.pdf.ink.toml   (beside the PDF, same folder)
version = 1
pdf_sha256 = "9f2c...e1"      # hash of the PDF the strokes were written on
pdf_pages = 12

[[stroke]]
id = 1
page = 3                      # 1-based in the file, as in the marks file
color = "black"               # a name from a fixed list, like MARK_COLORS
width = 1.5                   # points
points = [                    # x and y in points from the top left of the page
  [72.0, 110.5, 0],           # third value: milliseconds since the stroke began (optional)
  [72.8, 111.2, 16],
]
```

- **Coordinate space:** points from the top left of the page, the same as `rects` in the marks file (`docs/specs/pdf.md`).
- **Pressure:** not in the schema. Pressure can be added as a further value per point without a version change if the owner keeps
  it open (section 7, item 2). The schema reserves only the time value.
- **Limits (proposed, not measured):** at most 5 000 strokes per file (the marks limit); at most 2 000 points per stroke; a file
  over 8 MB is refused on read with a message. These are placeholders. Parse time on the reference machine must be measured before
  STORY-0264 adopts them.
- **Atomic writes and damage:** the same temp-file-then-rename rule as `pdf_marks.rs`; a damaged file is reported with its line and
  the viewer still opens.
- **Backups:** the file is part of the vault, like the marks file.

### 3.3 Why a separate file

1. The marks file is keyed by rectangles and text; strokes have neither. Mixing them gives the marks parser a second data model.
2. Stroke files can be large. A separate file means a large ink file cannot slow down or fail the highlights.
3. The 5 000 mark limit and its tests stay as they are.

The cost is one more sidecar. This note recommends it; the owner can overrule it.

### 3.4 Survival across moves and renames

| Event | Sidecar follows? | Basis |
|---|---|---|
| Rename inside the app | **Yes for marks. Ink must be added to the same code path** | `rename_pdf` moves only the notes file (`pdf_library.rs` lines 137 to 142). STORY-0264 adds the ink file there. |
| Rename or move in a file manager or the shell | **No.** The sidecar stays behind | Only the app's own paths are handled. This is today's behaviour for marks. |
| PDF replaced by a new revision, same name | Kept; pages may shift | Marks are re-matched by text with `relocate`. Strokes have no text, so they can only be matched by page; `pdf_sha256` shows that the file changed. |
| Vault folder moved | Follows if the whole folder moves | Sidecars sit beside the PDF. |

Recommendation: store `pdf_sha256` and `pdf_pages`; on open, a mismatch shows a line of text ("the PDF changed since these strokes were
written; they are shown on the same pages") rather than silently re-matching. Automatic re-matching across folders by hash is not
proposed: it needs a file index that does not exist yet. Hashing costs one read of the PDF; its speed is **unmeasured**.

### 3.5 P10: stroke format

Build the schema in our own code (a small `serde` struct, following the marks pattern), not an ink crate or InkML. The data is a short
list of points that must share the marks file's coordinate rule. InkML carries channels, contexts and brushes that we do not need. No
crate was found that owns this model in the sources read. A dependency would be added to solve about 150 lines. Verdict: **build**.

## 4. Handwriting recognition options

### 4.1 Image OCR versus stroke recognition

The strokes are already points, so a recogniser that reads **strokes** skips a rendering step. Image OCR needs the strokes
rasterised to a line image first, which adds a step, a resolution choice and a second place where quality can be lost. Both
kinds are listed.

### 4.2 Comparison

"Not measured" cells are blocking unknowns (section 6).

| Option | Local / cloud | Licence | Offline | Rust integration | German / English evidence | CPU time on reference |
|---|---|---|---|---|---|---|
| **TrOCR** `microsoft/trocr-base-handwritten` (image, single text line) | Local | MIT (model card) | Yes once downloaded | candle has a `trocr` example folder (listing opened), so it fits the candle dependency already in the tree | **English only**: fine-tuned on IAM; the card names no German data. **No accuracy figure on the card.** | Not measured. Autoregressive decoder; CPU cost is a real risk. Full pages need line segmentation first, which is not in the sources |
| **ocrs** (image) | Local | Apache-2.0 and MIT (repository) | Yes (runs models locally) | Runs models through the **RTen** engine (repository); Rust crate; pure Rust not checked | **Latin alphabet only, e.g. English; more languages "planned"**. Handwriting **not mentioned** | Not measured |
| **Tesseract** (image) | Local | Apache-2.0 (repository); Leptonica BSD-2-Clause | Yes | C/C++ library: bindings need FFI, which P9 forbids without an ADR | "More than 100 languages" (repository). Handwriting **not mentioned**. German **not named** on the repository page; the German model is **unverified** | Not measured |
| **Google ML Kit Digital Ink Recognition** (stroke input) | Local, on-device | **Not stated** on the page | **Yes**: "works fully offline"; language packs download as needed | Android and iOS only; no Rust path on desktop | "300+ languages across 25+ writing systems"; German **not confirmed** (the page links to a full list) | Not measured; not runnable on the reference machine |
| **Windows Ink recognition** (`InkRecognizerContainer`, constrained handwriting; `Windows.UI.Input.Inking.Analysis` for free-form ink) | Local (OS) | Part of Windows | **Not stated** on the page; recognition uses the installed recogniser and language pack | Windows only; needs the Windows API through bindings, which is `unsafe` at the FFI boundary (P9) | Per-language engines installed from Windows language settings; the language list is on another page (**unverified**) | Not measured; not runnable on the Linux reference machine |
| **MyScript** ink recognition SDK (stroke input) | Local or cloud | **Not stated** on the page | **Not stated**; the page says "cloud services" among its APIs | No Rust or C binding named | German **not named**; "Latin-script languages" is mentioned | Not measured |
| **Azure AI Vision Read**, handwriting (image) | Cloud (an on-premises container exists for the **legacy v3.2** API only) | Commercial service | Only via that container | HTTP client only | Handwriting listed for **German** and English among eight languages | Not applicable locally; latency not measured |
| **Google Cloud Vision** text detection, handwriting (image) | Cloud | Commercial service | No | HTTP client only | German **not listed** on the handwriting page; EU endpoint `eu-vision.googleapis.com` processes data only in the EU; **no retention or data-use statement** on the page | Not applicable |

Sources (all opened unless marked):

- TrOCR model card: https://huggingface.co/microsoft/trocr-base-handwritten (MIT; IAM fine-tuning; single text-line input; no accuracy figures; no German mention).
- ocrs repository: https://github.com/robertknight/ocrs (Apache-2.0 and MIT; Latin alphabet only; RTen engine; handwriting not mentioned).
- candle examples listing: https://github.com/huggingface/candle/tree/main/candle-examples/examples (`trocr` and `segment-anything` folders present; the listing is truncated, so a `whisper` folder is **unverified**).
- Tesseract repository: https://github.com/tesseract-ocr/tesseract (Apache-2.0; Leptonica BSD-2-Clause; more than 100 languages; handwriting and German not named).
- Google ML Kit Digital Ink Recognition: https://developers.google.com/ml-kit/vision/digital-ink-recognition (iOS and Android; fully offline; 300+ languages; no licence statement; German not confirmed).
- MyScript iink SDK: https://myscript.com/ink-recognition-sdk/ (cloud services mentioned; offline, licence, German and language bindings not stated).
- Windows Ink, constrained handwriting: https://learn.microsoft.com/en-gb/windows/uwp/ui-input/convert-ink-to-text (opened; API names and the installed-language-pack dependency confirmed; offline and language list not stated on this page). A second en-us path returned 404 in an earlier pass and was not retried.
- Azure AI Vision OCR overview: https://learn.microsoft.com/en-us/azure/ai-services/computer-vision/overview-ocr (opened; the page says it does **not recommend** the v3.2 OCR API or v2.1 RecognizeText; handwriting languages include German; on-premises container described for v3.2; current editions are OCR for images 4.0 and Document Intelligence Read).
- Google Cloud Vision handwriting: https://docs.cloud.google.com/vision/docs/handwriting (opened; EU endpoint; no retention statement; German not listed).

### 4.3 Accuracy: what can and cannot be said

- **No German or English accuracy figure with a source exists for any local recogniser in the sources read.** The only handwriting
  dataset named is IAM (English, TrOCR), and the TrOCR card gives no figure. The criterion "accuracy on German and English samples, with the
  source of each figure" cannot be met from the web.
- The owner or a test author would need a small set of German and English handwriting samples, ideally written on the intended touch
  hardware. Each shortlisted option would then be run on the reference machine under `docs/guides/BENCHMARKING.md`, with the model's
  SHA-256 and licence recorded, as STORY-0262 did. Nothing was run here, as instructed.

### 4.4 Shortlist (for measurement, not a choice)

1. **TrOCR through candle.** Fits the dependency already in the tree and is MIT. Risks: English-only training, no German figure, CPU cost,
   and the need for line segmentation.
2. **Windows Ink (stroke recognition through the OS).** Possibly the best stroke input, but Windows only, language-pack dependent, and its
   offline behaviour is not stated. It cannot run on the Linux reference machine.
3. **ocrs.** Pure Rust path through RTen and permissively licensed, but Latin printed text is the stated target; handwriting is unproven.
4. **Tesseract.** Broad language list, but an FFI boundary against P9 and no handwriting claim on the page.

Not shortlisted on the evidence read: ML Kit and MyScript (no desktop path; licence or offline not confirmed for MyScript).

### 4.5 P10: recogniser

Writing our own handwriting recogniser is not a reasonable comparison: it is a hard general problem that P10 says to buy. The question is which
runtime and model to buy. candle is already linked, so a candle model adds the least, subject to measurement. A second runtime (ONNX, FFI
engines) needs its own ADR. Verdict: **buy**, runtime to be chosen after measurement.

## 5. Cloud recognition and ADR 0009

ADR 0009 governs the vault agent. Recognition is not the agent, so applying its rules to a recogniser is an extension the owner should confirm
(EPIC-084 open question for STORY-0268). The rules, from `docs/adr/0009-ai-agent-for-the-vault.md`, Decision 4 and 6:

1. Off until the user turns it on, after a consent screen that says in words which content is sent (here: stroke data or the rendered line image).
2. Local providers need no consent screen. Whether a model server on localhost counts as local is an open question.
3. Keys live in `~/.config/studyfrog/secrets.toml` with mode `0600`, never in the vault or logs.
4. Every call has a timeout; errors are shown in words; nothing is retried silently.
5. Model or service output is untrusted text and is validated before use.

Cloud options, listed without a choice:

- **Azure AI Vision Read**: German handwriting is listed. It receives the image. Current editions are the Document Intelligence Read model and OCR for images 4.0; the page does not recommend the v3.2 API. Data handling points to the Microsoft Trust Center; retention was not read.
- **Google Cloud Vision handwriting**: German is not listed. An EU endpoint keeps processing in the EU. No retention or data-use statement is on the page, so the consent text could not state one.
- **MyScript** (cloud services are part of its SDK) and other cloud APIs were not surveyed.

## 6. Blocking unknowns and the stories they block

| Unknown | Blocks | Why |
|---|---|---|
| CPU time per page of each recogniser on the reference machine | STORY-0267 (budget and choice) | No measurement exists; the budget in this section depends on it |
| German and English accuracy for each shortlisted option | STORY-0267, STORY-0268 | No sourced figure; samples must be made |
| Licence and offline use of ML Kit and MyScript; offline use of Windows Ink | Any use of those options | Not stated on the pages read |
| Pen pressure stored or not | STORY-0264 (point format) | Changes the point format; the schema reserves time only |
| Touch hardware that must work first | STORY-0264, STORY-0266 | Decides which pointer events the viewer must handle |
| Whether finger touch writes or selects | STORY-0266 | Interaction rule (section 7) |
| Retention statement for any cloud recogniser | STORY-0268 | Not on the pages read for Google Cloud Vision; Azure not read in full |

**Per-page budget (proposed, placeholder):** 3 s of CPU time per full page of handwriting on the reference machine. It is not measured and
is listed for owner confirmation (section 7, item 3).

## 7. Decisions still open (for the owner; not decided here)

1. **Touch hardware first.** Options: (a) finger only, no pressure; (b) a pen through OS pointer events, with pressure if the device reports it; (c) both.
   **Recommendation:** (c), with finger support first, because finger input needs no pen; a pen adds pressure and palm rejection, which are tested later.
2. **Pen pressure.** Options: (a) ignore it; (b) store one value per point for later use, without drawing with it; (c) use it for width in the first release.
   **Recommendation:** (b). The schema can carry it without a version change; the cost is a larger file.
3. **Local recognition approach.** Options: (a) TrOCR through candle, after measuring German and English samples on the reference machine;
   (b) Windows Ink, Windows only; (c) ocrs; (d) Tesseract through FFI, which needs an ADR under P9; (e) ship the first release with conversion off,
   and offer manual text entry in the review dialog.
   **Recommendation:** measure (a) and (e) first. Choose (a) only if it stays within the budget in section 6 and the owner accepts its German accuracy;
   otherwise choose (e). Do not choose (b) or (d) without an ADR.
4. **Finger input writes or selects.** Options: (a) in write mode, finger and pen both write; (b) finger always pans and selects, and only the pen writes;
   (c) a toolbar switch chooses. **Recommendation:** (b). A stray palm or a scroll gesture cannot leave ink, and a touch screen is normally used to read.
   This affects STORY-0266.

Other EPIC-084 open questions are unchanged and not decided here: drag selects words or only pans (STORY-0265); whether the converted note keeps the
handwriting image (STORY-0267); whether a cloud recogniser is offered in the first release and whether localhost counts as cloud (STORY-0268).

## 8. Sources not opened or not confirmed

- ISO 32000-2 (PDF `/Ink` annotation, option C): not opened.
- InkML beyond its first 100 000 characters: **unverified** for the remainder.
- Windows Ink: offline operation and the language list are not stated on the page read; the language list is on a page not opened.
- MyScript: licence, offline use, German and bindings not stated on the page read.
- Google ML Kit: SDK licence and German not stated on the page read.
- Tesseract: the German model and handwriting are not stated on the page read.
- candle: a `whisper` folder exists or not is **unverified** (listing truncated).
- Azure AI Vision: retention and data-use terms were not read (linked from the Trust Center, not opened).
- Google Cloud Vision: retention statement absent from the page read; the service's data terms were not opened.
- Any German or English handwriting accuracy figure: none found.

## 9. Sample plan and error threshold (DEC-0018)

Added 2026-12-02 under DEC-0018 (decided from this research, status accepted), so STORY-0267 criterion 5 has a number to test against.

- **Sample set:** four writers per language (the owner plus three who agree to the fixture in writing), one page of about 10 lines each, written once on paper (scanned at 300 dpi) and, where the hardware allows, once on the touch device. Reference texts are stored in the repository; raw handwriting stays out of git unless a writer agrees. Synthetic samples test the Markdown parse only. CVL (CC BY-NC 3.0) and IAM (non-commercial, registration requested) are external cross-checks, not committed.
- **Threshold:** per language, on the whole sample set, character error rate at most 8 % and word error rate at most 20 %. German must pass on its own (DEC-0012 go/no-go). A recogniser that misses either bar is rejected and manual entry stays the only path.
- **Reasoning:** the best published TrOCR figure on IAM is about 3.4 % CER (secondary sources; the paper's table was not read). Own-hand touch samples are expected to be harder, so the bar allows roughly two to two and a half times that. WER runs about two to three times CER for word errors, which gives about 20 %. The reviewer, not the recogniser, is the safety net.

## 10. Update 2026-12-07: the stroke format as built

Sections 3.2 and 3.4 were written before STORY-0264 and STORY-0266 shipped. The code on this branch is the reference now:

- **File:** `name.pdf.ink.toml` beside the PDF (`crates/studyfrog-config/src/pdf_ink.rs`, `INK_SUFFIX`). `version = 1` (`INK_VERSION`).
- **Header keys:** `version`, `pdf_sha256` (empty when not known), `pdf_pages`. Strokes are `[[stroke]]` tables with `id`, `page`
  (1-based in the file), `color`, `width`, `points` (`[x, y]` or `[x, y, ms]`), and `pointer` (`mouse`, `touch` or `pen`; optional for
  strokes written earlier). Source: `crates/studyfrog-config/src/pdf_ink/parse.rs`, `crates/studyfrog-config/src/pdf_ink_pointer.rs`.
- **Coordinate space:** points in points from the top left of the page, as in the marks file.
- **Limits in code:** 5 000 strokes per file (`MAX_STROKES`), 500 per page (`MAX_STROKES_PER_PAGE`), 2 000 points per stroke
  (`MAX_POINTS`), width up to 20 points (`MAX_WIDTH`), colours `black`, `blue`, `red` (`INK_COLORS`). The 8 MB file limit in section 3.2
  is **not** in the code and is withdrawn unless the owner asks for it.
- **Pressure:** not stored. The `pointer` value `pen` is reserved and no v1 input path produces it (DEC-0010).
- **Rename:** `rename_pdf` moves the ink file with the PDF and the marks file (`crates/studyfrog-service/src/pdf_library.rs`, the
  `ink_from` / `ink_to` pair). Section 3.4's "must be added" is out of date.
- **Verdict on the format:** section 3.1 option A stands; the code follows it.

Recogniser status is unchanged: nothing was measured in this pass (no model download, no German or English samples). Criterion 2 of
STORY-0263 therefore stays open. The decision record is `docs/decisions/DEC-0049-pdf-ink-sidecar-and-recogniser-research.md`.
