# ADR 0016: Speech runtime for speech-to-text and speech output

- Status: **Accepted** by DEC-0030 (2026-12-05); first draft 2026-12-03, revised 2026-12-05 for STORY-0271
- Date: 2026-12-05
- Related: EPIC-083, STORY-0262 (done), STORY-0269 (done), STORY-0270 (backlog, not measured), STORY-0271, STORY-0272 (in progress), DEC-0009, DEC-0014, DEC-0015, DEC-0019

## Context

EPIC-083 asks whether local speech models are practical for StudyFrog. Two runtimes were measured for speech-to-text
on the same six FLEURS clips (three German, three English) under the quiet-load rules of `docs/guides/BENCHMARKING.md`:

- **candle** (Rust, `candle-core` 0.11, Whisper small f32, default threads). Measured in STORY-0262
  (`docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`, quiet batch) and in the three-runtime batch of 2026-12-03.
- **sherpa-onnx** v2.0.3, official release binary `sherpa-onnx-offline` (Whisper small fp32, 4 threads, and Parakeet
  TDT v3 int8). Measured in STORY-0262 (same results file) and in `docs/benchmarks/parakeet-spike-2026-12-02/results.md`
  and `docs/benchmarks/parakeet-spike-2026-12-03/results.md`.

STORY-0262 found candle a no-go for push-to-talk latency (RTF about 2.0 against about 0.96 for sherpa-onnx on the same
model) and left the German WER open: sherpa-onnx 5.1 % (3 errors of 59 words) against candle 1.7 % (1 error).
STORY-0269 added Parakeet TDT v3 int8 through sherpa-onnx and measured all three in one interleaved batch on 2026-12-03
(`docs/benchmarks/parakeet-spike-2026-12-03/results.md`), which puts the comparison on a single machine state.

The product has moved since the first draft. `crates/studyfrog-speech` (STORY-0272, in progress) runs the sherpa-onnx
release binary `sherpa-onnx-offline-tts` for English cards, with the Kokoro English voice `af_heart`, and plays the
result from memory. Speech output is therefore already on sherpa-onnx for English.

The German speech output side is not settled. STORY-0270 is in backlog and was re-scoped to a German Piper voice by
DEC-0015; its eSpeak-ng data licence check is open and it has no measurement. The official Kokoro release has no German
voice (`docs/benchmarks/kokoro-spike-2026-12-02/results.md`, DEC-0014).

## Figures: speech-to-text

All figures below come from the 2026-12-03 batch (`docs/benchmarks/parakeet-spike-2026-12-03/results.md`, one machine
state, 5 runs per language, medians). Peak RSS is given in GB as the results files state it (KiB divided by 10^6; that
file's column header reads "MB", which is a labelling error in the source).

| Runtime (model, precision) | RTF German | RTF English | Peak RSS German / English | WER German (errors of 59) | WER English (errors of 69) |
|---|---|---|---|---|---|
| candle (Whisper small, f32) | 1.052 | 1.083 | 1.91 GB / 1.91 GB | **1.7 %** (1) | 13.0 % (9) |
| sherpa-onnx (Whisper small, fp32) | 0.577 | 0.561 | 1.75 GB / 1.86 GB | 5.1 % (3) | 13.0 % (9) |
| sherpa-onnx (Parakeet TDT v3, int8) | 0.098 | 0.136 | 1.43 GB / 1.64 GB | 6.8 % (4) | 11.6 % (8) |

The 2026-12-01 quiet batch (`speech-spike-2026-12-01-sherpa/results.md`) gives the same ranking and is cited for the
STORY-0262 figures only: candle RTF 1.97 (German) and 2.02 (English); sherpa-onnx Whisper small 0.97 and 0.96; candle
1.91 GB peak RSS, sherpa-onnx 1.75 to 1.86 GB. Those rows were measured with 4 logical CPUs, governor `performance`
and turbo disabled, so they are not in the table above.

Limits: six clips, 59 and 69 reference words (one word is about 1.7 to 1.9 percentage points). Measured on the development
machine, not the owner's reference machine. RTF is the decoding time over the audio time and excludes model load.

## Figures: speech output

| Runtime, voice | Language | Result | Source |
|---|---|---|---|
| sherpa-onnx v2.0.3, Kokoro-82M v1.0, `af_heart` (speaker 3) | English | RTF median 0.661 (range 0.518 to 0.825, 5 runs), peak RSS 610,604 to 611,860 KiB, 19.36 s of audio | `docs/benchmarks/kokoro-en-spike-2026-12-02/results.md` |
| Kokoro, official release | German | No German voice exists. Not measured. | `docs/benchmarks/kokoro-spike-2026-12-02/results.md`, DEC-0014 |
| Piper through sherpa-onnx | German | Not measured. STORY-0270 is backlog; the eSpeak-ng licence is not checked. | STORY-0270, DEC-0015 |

The English output figures are from a different batch and text (five sentences) than the speech-to-text table, so they are
not compared with it. A 10-second answer at the median RTF takes about 6.6 seconds of processing; the budget is not set here.

## Decision (proposed)

1. **Runtime: sherpa-onnx**, the official release binary run as a child process, not built from source and not a crate
   in the workspace. candle is not chosen for speech-to-text. On the same model and precision (Whisper small f32 against
   fp32) its RTF is about twice that of sherpa-onnx (1.05 to 1.08 against 0.56 to 0.58 on 2026-12-03; 2.0 against 0.96
   on 2026-12-01), and its peak memory is the higher of the two. sherpa-onnx Whisper small decodes faster than real time;
   candle does not. candle stays in the product for the semantic answer comparison (`studyfrog-candle`, MiniLM); this
   decision concerns speech only.
2. **German WER point (STORY-0262), recorded here, not settled.** On Whisper small at the same precision, candle has
   1 German error and sherpa-onnx 3, on 59 words; Parakeet on sherpa-onnx has 4. These differences are one to three
   words on three clips. The results files do not establish their cause, and the three-clip set cannot separate 1.7 %
   from 5.1 % reliably. The runtime choice does not rest on German WER: it rests on the RTF and memory gap, which is far
   larger than the run-to-run spread. German accuracy is open and needs a larger German clip set (see Consequences).
3. **Model for the first release: decided, Whisper small int8 (DEC-0034, accepted 2026-12-05; DEC-0035 for the GUI choice).** On sherpa-onnx the candidates were Whisper small (fp32 and int8 both measured) and Parakeet TDT v3 int8 (faster and lower memory; higher German WER on this set). Parakeet's weights are CC-BY-4.0 (attribution required); Whisper's are MIT. Updated 2026-12-20 to match the decision records.
4. **Speech output: sherpa-onnx for English, measured** (STORY-0272). For German, sherpa-onnx is the planned runtime
   (Piper, DEC-0015) but nothing is measured. So the answer to "does one runtime serve both" is: yes as planned, and
   demonstrated for English only. If the German path needs another runtime, this ADR must be revised.
5. **Push-to-talk budget: not set by this ADR.** The latency figures are stated in Consequences.

## Build versus buy (P10)

- **Bought:** the sherpa-onnx release binary (onnxruntime bundled; no build from source, no system package). The Whisper,
  Parakeet and Kokoro model files, downloaded and verified by SHA-256 (STORY-0262, STORY-0269, STORY-0272 results files).
  `rodio` for audio output and `sha2` for model hashes, both as crates in `crates/studyfrog-speech/Cargo.toml`.
- **Built:** the `studyfrog-speech` runner (argument list, child process and error type in `runner.rs`),
  the WAV reader for the 16-bit mono file the runtime writes (`wav.rs`, about 90 lines, so no audio crate for it), the
  model presence and hash check (`model.rs`), and the playback wrapper (`playback.rs`). The reason is that each is small
  and specific to our one pinned voice; P10 keeps crates for hard general problems, and audio output is the one kept.
- **Not built, not used:** a sherpa-onnx binding crate (the child-process route is the default, so none is added), and a
  candle Whisper path in the product (candle is used for MiniLM only).
- **Research only:** the WER and RTF harness in `tools/speech-spike/`, outside the workspace.
- **Already in the product:** candle (`candle-core`, `candle-nn`, `candle-transformers` through `studyfrog-candle`).

## Consequences

- **Push-to-talk latency.** No budget is set, so no latency is declared met or unmet here. For a 10-second answer, the
  RTF medians give decoding times of about 10.5 to 10.8 s (candle), 5.6 to 5.8 s (Whisper small on sherpa-onnx) and 1.0 to
  1.4 s (Parakeet TDT v3 int8). These are RTF times, not measured answers: they exclude model load, and the first answer
  after start-up is not measured. The owner sets the budget; the STORY-0262 reading (candle a no-go) suggests Whisper small
  on sherpa-onnx is the nearest measured row to it.
- **Dependencies.** The product now has the `studyfrog-speech` crate with `rodio` and `sha2`, and it runs an external
  binary and model files. The model files are not in git; they are to be fetched through the model-download wizard rules
  (EPIC-083 follow-up 7), which are not yet built.
- **Licences to attribute in a shipped build** (not checked for the product): Parakeet CC-BY-4.0, Whisper MIT, Kokoro
  Apache-2.0 (model card), FLEURS CC-BY-4.0 (the test clips, not shipped).
- **Privacy.** The runtime is local and offline once the model files are installed. Audio does not leave the machine unless
  the user opts in (EPIC-083 privacy position). The opt-in cloud handwriting path (STORY-0268) is separate. Network-off
  runs have not been tested.
- **Missing figures, stated as missing:**
  - Binary size of the sherpa-onnx release and of a candle-based product build. No results file records either.
  - Licence of the sherpa-onnx runtime. Its Apache-2.0 licence is quoted in DEC-0009 and the Parakeet export is recorded as
    Apache-2.0, but the runtime licence was not read in a results file. The candle crate licence was not read either.
  - German speech output (Piper or any other German voice): not measured.
  - Product-build memory and latency: only the research spike is measured.
  - int8 Whisper small: measured through sherpa-onnx (DEC-0034); no int8 candle build exists.
- **Second reader.** The figures were checked against their results files by the author (AGT-003). The second-reader check
  required by STORY-0271 is still open and is recorded in its review note when done.
- **Follow-up stories to file (not decided here, no new run in this ADR):**
  1. Whisper small int8 through sherpa-onnx, on the same interleaved quiet batch (the int8 files are in the release archive).
  2. A larger German clip set, sized in its story, measured on Whisper small and Parakeet.
  3. German speech output through sherpa-onnx after the eSpeak-ng licence check (STORY-0270).
  4. The runtime binary size and licence, read from the release, for the packaging decision.
  5. First-answer latency including model load, on the quiet gate.

## Open for the owner

- Accept or reject this ADR, and the runtime choice in item 1.
- Choose the model for the first release (item 3): decided by DEC-0034; no longer open.
- Set the push-to-talk budget. This ADR does not set one.
- Decide the German speech output path (Piper after the eSpeak-ng licence check, or a community Kokoro fine-tune, per
  `docs/benchmarks/kokoro-spike-2026-12-02/results.md`, section 7).
- Accept that this ADR is written before STORY-0270 is done, which STORY-0271 lists as a dependency. The German output
  part is open because of it.
