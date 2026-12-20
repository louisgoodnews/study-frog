# Handwriting measurement plan: the values DEC-0018 leaves open

Date: 2026-12-20. Status: research, no decision. Item: STORY-0263 (criterion 2 stays open). Agent: AGT-219.
Builds on DEC-0018 (sample plan and error bar), DEC-0090 (German TrOCR fine-tune is the measured candidate),
`docs/research/handwriting-options.md` (AGT-209) and STORY-0267 (criteria 4, 5 and 7).

## 1. Provenance and limits

- **Nothing was measured or built.** No cargo command, no model download, no test run (DEC-0087).
- **No recogniser code exists on main.** A grep of `crates/` finds no TrOCR, line segmentation, rasteriser or
  recogniser constant. The only ink constants are `ERASE_REACH = 4.0` (`crates/studyfrog-ui/src/pdf_ui/ink.rs`,
  line 9) and the stroke width rules in `crates/studyfrog-config/src/pdf_ink/parse.rs` (width above 0 and at most
  20 points, line 70). The schema example uses `width = 1.5` points (`docs/research/pdf-ink-and-recognition.md`, section 3.2).
  So every recogniser value below is a proposal, not a copy of existing code.
- **Reference machine.** Figures are labelled **development machine** until the owner names the reference machine.
  The only machine identity on record is `homebox-ref`, an i5-10210U with 8 logical CPUs (`docs/benchmarks/reference-1.0.0/machine.txt`),
  and ADR 0014 calls it the reference machine. The owner has not confirmed that name for this budget.
- **Sources checked in this pass:** the TrOCR paper's HTML version (arXiv 2109.10282v5, Table 4 and settings),
  the `preprocessor_config.json` of `microsoft/trocr-base-handwritten` and of `fhswf/TrOCR_german_handwritten`
  (both opened), and the `fhswf/TrOCR_german_handwritten` model card.
- **Correction to AGT-209.** `handwriting-options.md` (section 6, question 5) says "3 s of CPU per page ... a placeholder
  from DEC-0018". DEC-0018 contains **no per-page budget number**. Its consequences only say that the measurement waits
  for "a quiet machine (load below the gate in `docs/guides/BENCHMARKING.md`)". The 3 s figure has no source on record.
- **Verified now, unverified before:** the TrOCR IAM CER (base 3.42 %, large 2.89 %) that DEC-0018 quotes as
  "about 3.4 %" is now read from the paper's Table 4. The paper reports **CER only, no WER**.

## 2. Line-spacing factor (rendering and segmenting lines)

Input is stroke points (`pdf_ink.rs` schema, points in points). A line grouping step does not exist yet. Segmentation
works on the stroke bounding boxes: strokes are grouped into lines by a horizontal projection profile, then the gap
between line bands sets the line height.

- **Option A: 1.0 x the stroke-band height.** Lines are cut tight. Risk: descenders and capitals of one line touch the next.
- **Option B: 1.5 x the mean line band height.** Leaves a gap of half a line between bands. Common in document layout code
  as a default; **no source was read for this figure in this pass** (unverified).
- **Option C: 2.0 x.** Safer for clipped strokes, but it wastes model input pixels, which the 384 px input already limits.

**Recommendation: B (1.5), with the band height taken as the median of the line's stroke heights.** It is the middle choice
and it keeps neighbouring lines out of the crop. Test it on the sample set with a count of segmentation errors (a line split
or a line merged), not with the recognition error only.

**Owner decides:** whether a page with lines written at a slant or in two columns is in scope for the first release.

## 3. Pen radius (rendering stroke input to an image)

The pen radius sets how thick the rasterised stroke is, in image pixels. It depends on the scale (pixels per point) and on the
stroke width. The stored width is 1.5 points in the example and at most 20 points in the parser.

- **Option A: radius = half the stroke width, in pixels, with a minimum of 1.** At 3 px per point a 1.5 pt pen gives radius 2 px.
  Matches what the owner sees on screen.
- **Option B: fixed radius of 2 px in the 384 px input, whatever the stroke width.** Simple. It ignores the width the person chose,
  which is a rendering choice the model does not need.
- **Option C: radius from pressure.** Pressure is not stored (DEC-0049, open question 2). Not possible in the first release.

**Recommendation: A, with a floor of 1 px and the scale fixed so that a text line of about 28 points (roughly a 1 cm line) maps
to a band of about 96 px.** That gives about 2.9 px per point, so a 1.5 pt pen is radius 2 px. The radius is rounded to whole pixels
and the value is checked once on the sample set by eye: a stroke that fills the counter of an "o" or closes the gap between two
letters is too thick.

Note: the candle TrOCR example and the model card say nothing about pen width, so this value is **a proposal, unverified against
the model's training image style**. The IAM training images are scans of pen on paper, which argues for a radius that gives a clear,
dark stroke, not a thin line.

## 4. Image size fed to the German TrOCR model

Verified: `fhswf/TrOCR_german_handwritten` has `preprocessor_config.json` with `size: {height: 384, width: 384}`, resample 2
(bilinear), mean and std 0.5 (opened). The base model also uses 384 (opened). The TrOCR paper states 384x384 for its encoders
(Settings section, read from arXiv 2109.10282v5). The processor resizes every image to 384 x 384 **without keeping the aspect ratio**.

Consequence: a long line (10 to 12 words) written at a natural aspect would be squashed horizontally, and the model has been
trained on that squash. The choice is therefore about how the line is placed in the square.

- **Option A: stretch the line to 384 x 384.** Native processor path, no extra code. A 10-word line becomes very narrow letters.
- **Option B: keep the aspect and pad the line to a white 384 x 384 square, rendered at the scale in section 3.** Letters keep
  their shape. Lines longer than the square are split at a word boundary into two images.
- **Option C: render at 2 x (768 px wide) and let the processor downscale.** More detail in the stroke edges. About four times
  the pixels, so more encoder work. No evidence in this pass that it helps accuracy.

**Recommendation: B.** It needs one rendering function and one splitting rule, both small, and it keeps the glyph shapes near the
training distribution. The processor path stays unchanged. Measure A and B on the same samples before the choice is final, and
record the split count per page, since splitting adds images. **Option C is not recommended without a measurement.**

Note: the large model's encoder cost scales with the number of image patches, and 384 x 384 at 16 px patches is 576 patches. So
the input size is fixed by the model, not by a choice that trades speed for quality (see section 5).

## 5. Per-page recognition budget (the placeholder in DEC-0018)

DEC-0018 has no number. DEC-0090 says the placeholder "stays until the owner changes it". This section proposes one and says how
to measure it.

Arithmetic only, not measured. The German fine-tune is large (about 0.6 B parameters, computed from its card). Its encoder is a
ViT-large at 576 patches, about 0.3 B parameters in the encoder, so roughly 350 GFLOP per line image. A four-core laptop CPU in
fp32 does perhaps 50 to 150 GFLOP/s in practice. That puts the encoder at roughly 2 to 7 s **per line** before decoding. A typical
handwritten page of 20 lines would then take far longer than 3 s. **The 3 s figure is very likely unreachable for the German large
model on this class of CPU.** This is an estimate, not a result; the measurement settles it.

- **Option A: 3 s per page (the AGT-209 figure).** Unsourced. Likely fails for the large model on the development machine. Not recommended.
- **Option B: 30 s per page of 20 lines, wall clock, run in the background.** About 1.5 s per line. Conversion runs off the UI thread
  (STORY-0267 criterion 7), so the user waits on a progress view, not on the frame loop. Consistent with DEC-0006 (a budget is a UX
  threshold and is not raised to fit a number).
- **Option C: no fixed budget; report the measured figure, and let the owner set it after the first run.** Honest, but leaves the
  criterion open.

**Recommendation: B, as the proposed number, labelled development-machine until the owner names the reference machine.** Measure it as:
a 20-line page of the owner's samples (or a rendered page of the same shape), run three times on an idle machine with the rules in
`docs/guides/BENCHMARKING.md` (load below the gate, one busy process at most), taking the median of the three wall-clock times for
the whole page including segmentation and rendering, not the model alone. Record the thread count, the CPU model and the rustc
version with the figure. If the median is over 30 s, the first release ships manual entry (DEC-0090 fallback), and the owner
decides whether to raise the budget by decision, not by moving the number.

**Owner decides:** the budget number, and whether a page-long background job with a progress view is acceptable for the first release.

## 6. The error threshold (8 % CER on the owner's samples)

DEC-0018 sets CER at most 8 % and WER at most 20 % per language, on the whole set. Confirmed with one change of wording.

**Computation (proposed, to be written into `docs/research/pdf-ink-and-recognition.md` section 9):**

1. Normalise both the reference text and the recogniser output with the same steps: Unicode NFC, collapse runs of whitespace to
   one space, trim the ends. **Case is kept** (the TrOCR paper's IAM CER is "case-sensitive", read from arXiv 2109.10282v5, so this
   keeps the figures comparable). Punctuation is kept.
2. CER = (substitutions + deletions + insertions) / reference characters, with Levenshtein distance over Unicode scalar values, summed
   over the whole language set (pooled, not an average of per-page rates).
3. WER = the same counts over whitespace-separated tokens after step 1.
4. Umlauts and sharp s count as one character each (NFC form), so "ä" is a single error, not two.

**Options for the threshold:**

- **Option A: keep DEC-0018 (CER 8 %, WER 20 %, pooled, per language).** Consistent with the record. Carries the sampling problem in
  section 7.
- **Option B: add a per-writer ceiling, for example no writer above 12 % CER.** Stops one bad hand passing by averaging. Not in
  DEC-0018. Needs the owner's decision.
- **Option C: case-insensitive CER.** Easier to pass, but it hides the capitalisation errors a learner would see in their own notes.
  Not recommended.

**Recommendation: A, with B added as a second condition for the German go/no-go** (decide by owner). Failure is: pooled CER above 8.0 %, or
pooled WER above 20.0 %, or (under B) any writer above 12 % CER. Report the figures to one decimal place, with the character count and the
token count, so the next person can recompute them.

Note: DEC-0018 states WER is "roughly two to three times CER". That ratio is **not sourced** and is not re-checked here. The WER bar should
be judged on its own result, not on the ratio.

## 7. The sample set

DEC-0018 decided option S4: four writers per language (the owner plus three), about 10 lines each, one page each, written with
pen on paper (scanned at 300 dpi) and, where the hardware allows, on the touch device. That decision stands. Three points are added here.

**a. Size.** Four writers x 10 lines x about 65 characters is about 2,600 characters per language. The error count is not the limit: the
limit is the number of **independent** writers. Errors cluster by hand, so 2,600 characters from four hands give a far wider
uncertainty than the usual character-count estimate suggests. Options:

- **A: DEC-0018 as written (4 writers, 1 page each).** Smallest. The uncertainty is large.
- **B: 6 writers, 1 page each.** Better spread between hands. Three more people to ask.
- **C: 4 writers, 2 pages each.** Same number of people, twice the text. Helps within-writer variation, not between-writer spread.

**Recommendation: C for the first measurement, and B if the owner can find two more writers.** The first measurement is a go/no-go, so
it should not rest on one hand per language. Report the CER per writer as well as pooled, so the spread is visible.

**b. Input path.** STORY-0267 converts **strokes**, not scanned paper. The paper scans in DEC-0018 test a different input (an image with no
stroke data). They can show whether the German model reads handwriting at all, but they do not test the product path. **Recommendation:
the primary set is pen or touch strokes recorded through the sidecar format; the paper scans are a secondary cross-check.** If the touch
hardware is not available (DEC-0007, open), the primary set is pen strokes from a tablet or a mouse, labelled with its pointer type, and
the owner decides whether mouse strokes count.

**c. Writing styles.** Mix print and cursive across the four hands, and include at least one left-handed writer if one is available. Do not
pick the styles to make the number pass; record each writer's style as print, cursive or mixed, in the manifest.

**d. How the owner collects them.** Each writer copies the same fixed reference text (written by the owner, containing no personal data), so
the reference is exact and no transcription step is needed. The writer signs a consent note for the fixture, as DEC-0018 requires. The owner
collects the scans or stroke files and checks each reference text by eye after writing.

**e. Storage, without personal data in git.**

- **In git (committed):** the reference texts (owner-written, neutral), a manifest with writer pseudonyms (W1 to W4), style, pointer type, date,
  character count, and the SHA-256 of each sample file. No names, no addresses, no scans, no stroke files. Put the manifest under
  `docs/benchmarks/handwriting-spike-<date>/`, the same pattern as the speech spike.
- **Outside git:** the scans and stroke files in an owner-only folder, such as `~/.cache/studyfrog-handwriting-samples/`, with the
  pseudonym-to-person key kept only by the owner. The owner checks the hashes against the manifest before each run.
- **Not used:** the CVL German and English texts are CC BY-NC 3.0 (non-commercial). They may be used once as an external cross-check on
  the owner's machine, and their results may be reported, but their files are not committed (DEC-0018, option S2).

**Owner decides:** the number of writers (4 or 6), the number of pages (1 or 2), whether touch hardware is required for the primary set,
and whether mouse strokes count.

## 8. Summary of recommendations

| # | Value | Recommendation | Proposed number | Status |
|---|---|---|---|---|
| 1 | Line spacing | B: 1.5 x median stroke band height | 1.5 | proposal, unmeasured |
| 2 | Pen radius | A: half stroke width in pixels, floor 1 px, about 2.9 px per point | 2 px at 1.5 pt | proposal, unverified against the model |
| 3 | Image size | 384 x 384 (verified); pad and keep aspect (B), split long lines | 384 px | size verified; layout proposed |
| 4 | Per-page budget | B: 30 s wall clock for a 20-line page, median of 3 runs | 30 s | proposal, development machine label |
| 5 | Error threshold | A: CER 8 %, WER 20 %, pooled per language, case kept; optional per-writer 12 % ceiling | 8 % / 20 % | confirmed, computation written out |
| 6 | Sample set | C: 4 writers x 2 pages, touch or pen strokes primary, paper secondary | 4 x 2 | proposal, owner to confirm |

## 9. What the owner still has to decide

1. The reference machine's name, so the budget and the figures can drop the development-machine label.
2. The budget number (section 5, B proposed) and whether a background page job is acceptable for the first release.
3. Whether a per-writer ceiling joins the pooled threshold (section 6, option B).
4. Two or four more writers, and one or two pages each (section 7).
5. Whether touch hardware is required for the primary sample set, and whether mouse strokes count (DEC-0007 and section 7b).
6. Licence and use of the German model and its dataset, the pinned revision and the SHA-256 (DEC-0090, `handwriting-options.md` section 6).
7. The line-spacing and pen-radius values are proposals: the owner accepts them for the first measurement or asks for a second option.

## 10. Sources

- TrOCR paper, Table 4 (IAM CER: base 3.42, large 2.89) and settings (384 x 384): https://arxiv.org/html/2109.10282v5 (opened)
- `microsoft/trocr-base-handwritten` preprocessor config (size 384, bilinear, mean and std 0.5): https://huggingface.co/microsoft/trocr-base-handwritten/raw/main/preprocessor_config.json (opened)
- `fhswf/TrOCR_german_handwritten` preprocessor config (size 384 x 384): https://huggingface.co/fhswf/TrOCR_german_handwritten/raw/main/preprocessor_config.json (opened)
- `fhswf/TrOCR_german_handwritten` model card (CER 4.1 %, WER 17.5 %, test split not named, dataset licence not stated): https://huggingface.co/fhswf/TrOCR_german_handwritten (opened)
- Repository: `crates/studyfrog-ui/src/pdf_ui/ink.rs`, `crates/studyfrog-config/src/pdf_ink/parse.rs`, `docs/research/pdf-ink-and-recognition.md` section 3.2, `docs/benchmarks/reference-1.0.0/machine.txt`, `docs/guides/BENCHMARKING.md`, DEC-0006, DEC-0018, DEC-0090.
