# DEC-0018: Handwriting sample plan and error threshold for STORY-0267 recognition

- **Status:** accepted
- **Date:** 2026-12-02
- **Decided by:** coordinator, under the owner's 2026-12-02 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** STORY-0267, DEC-0012
- **ADR:** none

# DEC-0018: Handwriting sample plan and error threshold

## Context

STORY-0267 criteria 4 and 5 (and 1, 3, 7) wait on two numbers that DEC-0012 step 2 requires before any recogniser is
wired in: the German and English sample set the recogniser is measured on, and the error threshold a recogniser must
meet to be accepted. `docs/research/pdf-ink-and-recognition.md` contains neither. The owner asked that these be decided
from research and recorded, not handed back.

Facts that bound the choice:

- No handwriting measurement exists on record. `docs/benchmarks/` has German and English WER only for read speech
  (FLEURS, Whisper and Parakeet, `docs/benchmarks/speech-spike-2026-11-30/wer.txt`, `parakeet-spike-2026-12-02/results.md`).
  Those figures are ASR on clean read speech. They are context for what a reviewed text costs, not evidence for
  handwriting.
- TrOCR (`microsoft/trocr-base-handwritten`, the DEC-0012 Option 2 candidate) is trained on IAM, which is English only.
  Its published IAM figure is a CER of about 3.4 % for the base-size model, quoted by secondary sources (TrOCR paper,
  arXiv 2109.10282; the paper's own table was not read in this pass, so the figure is **unverified** at source). No WER
  figure was confirmed. No German figure exists.
- STORY-0267 design notes: recognised text is never saved without a person reading it, "because recognition errors
  look like the learner's own words." The review is the safety net, so the threshold governs review effort, not
  perfect output.
- DEC-0007 and DEC-0012: pen and finger input are both open for the sample hardware; the owner's touch hardware is
  not measured.
- Commit rule: no third-party or personal handwriting enters git without consent (samples below are personal data
  when they show the owner's hand).

## Options

### Sample plan

**Option S1: Owner-only samples, one writer.** Cheapest. Rejected: one hand cannot show whether the recogniser
generalises, and the owner is the writer whose review effort matters, so one writer gives no spread.

**Option S2: Public-domain or open-licence handwriting datasets only.**
- CVL database (TU Wien): German and English, 310 or 311 writers (sources differ), 7 texts per writer (1 German, 6
  English). Licence: CC BY-NC 3.0 (non-commercial research only), per https://cvl.tuwien.ac.at/?p=2447 and the
  database page. Usable to measure. Not usable to ship in the repository (NC licence) and not a fit for a product
  test fixture. Its German texts are a fair German test, and it is the only German dataset found with a clear
  licence. The registration status of its download page was not confirmed (**unverified**).
- IAM handwriting database (Bern): English only. Non-commercial research use, with registration requested
  (https://fki.tic.heia-fr.ch/databases/download-the-iam-handwriting-database). Usable as an English measurement
  reference, with the same restriction. Not committed.
- Rejected as the primary set: these are scans of paper, not pen-on-touch ink, and their writing conditions differ
  from STORY-0264 input. They can only supply an external cross-check.

**Option S3: Synthetic samples (fonts, rendered strokes).** Cheap and reproducible, but a rendered font has no
writer variation. It can test the pipeline and the Markdown parse (criterion 4), not accuracy. Rejected as the
go/no-go basis. Accepted for the criterion 4 parse test only.

**Option S4 (chosen): Owner-written samples, supplemented by one open cross-check.**
- Languages: German and English, each measured separately. German is the go/no-go check (DEC-0012).
- Writers: 4 hands per language. The owner plus 3 others (family, study partners) who agree to the fixture licence
  in writing. Mix print and cursive across them.
- Pages: each writer writes 1 page per language, about 10 lines of 8 to 12 words, from a fixed text the writer
  copies. Reference text is stored alongside, so it is an exact transcription, not an ASR-style reference.
  Expected size: about 4 × 10 × 10 = 400 words per language, roughly 2,500 characters per language. This is enough
  for a CER with a visible error count (about 2,500 characters: a 1 % change is 25 characters).
- Conditions: each writer writes once with pen on paper (scanned at 300 dpi, grayscale) and once with pen on the
  touch hardware, as stroke input through the STORY-0264 format, if the hardware is available. Finger input is
  added only if DEC-0007 Question 4 ends with finger writing. Pen pressure is not recorded for the first sample set.
- Who supplies: the owner collects paper scans and PDF stroke files from the writers and checks each reference text
  by eye. The repository receives only the reference texts and the file hashes. Raw handwriting is kept in the
  owner's cache (as the speech clips are, `~/.cache/studyfrog-speech-spike/`), not in git, unless the writers agree
  to a fixture.
- Cross-check: the CVL German and English texts, run once for each option, as an external reference. Not committed.

### Error threshold

Two rates per language, on the owner's sample set: character error rate (CER) and word error rate (WER), each as
errors over reference characters or words, with the normalisation written next to the result.

**Option T1: Match the best published handwriting result (CER 3 %, WER about 10 %).** Rejects every realistic option
on the basis of an English, clean, benchmark result. Not justified for an own-hand, touch-written sample.

**Option T2: Loose tolerance (CER 15 %, WER 35 %).** At one wrong word in three, a reviewer rewrites the note rather
than correcting it. The review step would then carry the whole conversion, and the story's aim (a draft that saves
time) fails.

**Option T3 (chosen): CER at most 8 % and WER at most 20 % per language.**
- Reasoning: the published English figure for the best-known local candidate is about 3.4 % CER on a benchmark. An
  owner's own hand on touch hardware, with no fine-tuning on the owner, is expected to be harder. Allowing about a
  factor of two to two and a half over the benchmark gives 8 %.
- WER is roughly two to three times CER for word-level errors in this kind of OCR, because one wrong character often
  splits a word. CER 8 % therefore corresponds to a WER near 20 %. One wrong word in five is still a correction task,
  not a rewrite: a 10-line page holds about 10 wrong words, each found by the reviewer reading the Markdown.
- The reviewer, not the recogniser, is the safety net, so the bar is about review effort. The speech spike's
  measured WER (German 1.7 % to 6.8 %, English 11.6 % to 13.0 % on clean FLEURS read speech, `wer.txt`, `parakeet-spike-2026-12-02/results.md`)
  is a floor, not a target: handwriting is harder.
- Both thresholds must hold for each language on the whole sample set (not per writer), so one bad writer does not
  pass by averaging. German must pass on its own (DEC-0012 go/no-go).

## Decision

1. **Sample set:** Option S4. Four writers per language (owner plus three), one page of about 10 lines each, written
   once on paper (300 dpi scan) and, where the hardware allows, once on the touch device. Reference texts stored in
   the repository; handwriting kept out of git unless a writer agrees in writing. Synthetic samples test the Markdown
   parse only. The CVL set is an external, non-committed cross-check (CC BY-NC 3.0: non-commercial research use only).
2. **Error threshold:** Option T3. Per language, on the whole sample set: CER at most 8 % and WER at most 20 %. German
   must meet both on its own to pass the go/no-go; English must meet both for the recogniser to ship for English.
   A recogniser that misses either bar is rejected and manual entry (DEC-0012 Option 1) stays the only path.
3. The threshold is written into `docs/research/pdf-ink-and-recognition.md` (new section 9) so STORY-0267 criterion 5
   can refer to it, as DEC-0012 asks.

## Consequences

- STORY-0267 criterion 4 (parse on the sample set) can use the synthetic samples now. Criterion 5 waits for the owner's
  samples and one measurement run on a quiet machine (load below the gate in `docs/guides/BENCHMARKING.md`).
- The owner must supply: 3 writers per language beyond the owner, their written consent to the fixture, and the paper
  scans and touch-device stroke files. Nothing else in this decision requires the owner's samples to exist before
  Step 1 (manual entry) is built.
- No measurement is run by this decision. The threshold is a bar, not a result. If the measured CER on German is
  between 8 % and 12 %, the owner decides whether to accept a longer review or to reject the recogniser; this record
  does not pre-decide that case.
- The threshold is tied to the benchmark-derived factor (two to two and a half times the published 3.4 % CER) above. If a primary-source TrOCR table gives a different
  IAM figure, the factor in Option T3 is re-stated, not the bar moved silently.
- STORY-0267 stays in `review`. No issue file or `BOARD.md` entry changes with this record.

## Sources checked in this pass

- CVL database licence (CC BY-NC 3.0, non-commercial research): https://cvl.tuwien.ac.at/?p=2447
- IAM handwriting database terms (non-commercial research, registration requested): https://fki.tic.heia-fr.ch/databases/download-the-iam-handwriting-database
- TrOCR IAM CER (secondary sources only; original paper arXiv 2109.10282 not read for its table): https://arxiv.org/pdf/2109.10282.pdf
- Speech WER baselines: `docs/benchmarks/speech-spike-2026-11-30/wer.txt`, `docs/benchmarks/parakeet-spike-2026-12-02/results.md`
