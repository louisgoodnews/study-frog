# DEC-0009: Speech runtime: candle or sherpa-onnx

- **Status:** accepted
- **Date:** 2026-12-01
- **Decided by:** coordinator, under the owner's 2026-12-01 instruction to decide from research
- **Research:** not recorded in this format; see Context and Options
- **Items affected:** EPIC-083, STORY-0262
- **ADR:** ADR 0004, ADR 0014

## Context
EPIC-083 (local voice) needs one speech-to-text runtime before the push-to-talk feature (EPIC-083 follow-up 5) can set its
latency budget. Its research note (`docs/research/voice-local-models-report.md`, section 9) names candle first and sherpa-onnx
as the alternative. STORY-0262 measured Whisper small on both on the reference machine (ADR 0014: Intel Core i5-10210U). The
ADR for the runtime is STORY-0271, which waits for the Parakeet (STORY-0269) and Kokoro (STORY-0270) spikes. Both are still
`backlog`, so no Parakeet or Kokoro figure exists.

Format note: `docs/decisions/README.md` and DEC-0001 to DEC-0005 are on the branch `docs/decisions-log` (commit 9c2b2251), not on
`main`. This file was written on the research branch from `main`, so it must be rebased onto that branch before merge. The number
DEC-0009 leaves a gap at 0006 to 0008 on that branch.

## Options

### Option A: candle, Whisper small (f32)
- **Measured (quiet batch, `docs/benchmarks/speech-spike-2026-12-01-sherpa/quiet/candle-<lang>-run<i>.txt`):**
  - RTF median 1.97 German (range 1.96 to 1.99) and 2.02 English (range 1.96 to 2.10).
  - Peak RSS 1.91 GB in every run (the 2026-11-30 batch gives the same figure, 1,910,424 to 1,911,008 KiB).
  - WER (run 1, 3 FLEURS clips per language): German 1 error in 59 words (1.7%); English 9 errors in 69 words (13.0%).
- **Runs and load:** 5 runs per language, interleaved with sherpa-onnx, 4 threads (4 logical CPUs, SMT off, governor
  `performance`, turbo disabled). Each run started at a 1-minute load of 1.81 to 1.99 (German) and 1.70 to 1.97 (English).
  Machine file: `quiet/machine-after.txt` (load 3.59 at the end, commit e0187334).
- **Licence:** candle is at https://github.com/huggingface/candle; its licence was not checked in this session (unverified). The
  Whisper model is MIT (https://github.com/openai/whisper, cited by the report, not re-fetched here, so unverified in this session).
  Model card: https://huggingface.co/openai/whisper-small.
- **Offline use:** the weights are local files read into memory (`model.safetensors`, 966,995,080 bytes). A network-off run has not
  been tested.
- **Build cost:** already in the product. `candle-core`, `candle-nn` and `candle-transformers` 0.11 are workspace dependencies behind
  `crates/studyfrog-candle` (ADR 0004), so Whisper adds model code, not a second tensor runtime. The spike itself is a standalone tool
  (`tools/speech-spike/`), not a workspace member. The app binary-size impact was not measured.

### Option B: sherpa-onnx, Whisper small (fp32)
- **Measured (same quiet batch, `docs/benchmarks/speech-spike-2026-12-01-sherpa/quiet/sherpa-<lang>-run<i>.txt`):**
  - RTF median 0.97 German (range 0.93 to 1.05) and 0.96 English (range 0.90 to 1.03).
  - Peak RSS 1.75 to 1.77 GB (German) and 1.82 to 1.86 GB (English).
  - WER (run 1): German 3 errors in 59 words (5.1%), all on one clip (`de_de_1586`, "did not finish" heard as "Diddnert Fingisch");
    English 9 errors in 69 words (13.0%), the same errors as candle.
- **Runs and load:** 5 runs per language in the same interleaved batch and load gate as Option A, 4 threads. The sherpa transcripts
  were identical across the five runs (checked by diff). The contended sherpa batch of 2026-12-01 (loads 15 to 36; RTF 4.1 to 6.5) is
  a record only and is not used.
- **Licence:** sherpa-onnx is Apache-2.0 (https://github.com/k2-fsa/sherpa-onnx, cited by the report; not re-fetched here, so unverified
  in this session). The model is the sherpa export of `openai/whisper-small` (MIT, see Option A):
  https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-whisper-small.tar.bz2.
- **Offline use:** local encoder and decoder files (`small-encoder.onnx` 409,528,992 bytes, `small-decoder.onnx` 559,127,829 bytes).
  A network-off run has not been tested.
- **Build cost:** a new native dependency for the product (a shared library with onnxruntime bundled in the release tarball, plus a
  C API or a Rust binding). The spike used the official v2.0.3 release binary: no build from source, no workspace crate, which meets the
  P10 note for the spike. Packaging on each platform, including the AppImage, is not measured (report section 11, question 4).

### Option C: sherpa-onnx, Parakeet TDT 0.6B v3
- **Not measured.** STORY-0269 is `backlog`, and no `speech-spike-*-parakeet` folder exists. No RTF, peak memory or WER is available
  on our clips.
- **Published figures (not ours, unverified here):** Fleurs WER 5.04% on the full set, greedy (model card, quoted by the report:
  https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3). The card lists 25 European languages, including German, and "at least 2 GB RAM
  to load". Weights: `model.safetensors` 2,508,311,120 bytes (Hub listing read 2026-12-01, per the report). Licence CC-BY-4.0 (card
  `cardData`; attribution needed). Its sherpa-onnx path was not verified here, and the report found no candle port.
- **Licence and offline use:** as above; offline use is expected from local files but is not tested.
- **Build cost:** the same native library as Option B, if sherpa-onnx is chosen. Nothing extra for the build.

## Decision
**Accepted 2026-12-01 as recommended in this record; see Consequences for what it means for the work items.

**Recommendation (for the owner to accept or reject): sherpa-onnx with Whisper small (fp32) as the speech runtime candidate for
STORY-0271, with Option A as the fallback.** Reasons:
1. On the same clips, load and machine state, sherpa-onnx takes about half the processing time of candle (RTF 0.96 to 0.97 against
   1.97 to 2.02). The ranges do not overlap, so the gap is not load noise.
2. Peak RSS is lower (1.75 to 1.86 GB against 1.91 GB), and English WER is equal.
3. The cost is German WER: 5.1% against 1.7%, which is 2 more words wrong on one clip of 59 words. With 3 clips this is an indication,
   not a settled difference, so it is a condition on the decision, not a reason to reject sherpa-onnx.
4. Candle is already a product dependency, which is its strength. The cost of sherpa-onnx is a native library and its packaging, which
   the owner must accept (report section 11, question 4). The RTF gap is large enough to justify that cost for push-to-talk.

**Is a further run required?**
- **For the runtime ranking, no.** The quiet batch meets the gate written in STORY-0269 and in `docs/guides/BENCHMARKING.md`
  (1-minute load under 2.0; all 20 runs started between 1.70 and 1.99). The ~2x gap is far above the run-to-run spread. The load was
  near 2 on a 4-CPU machine, so the absolute figures are not idle figures. They are valid for the comparison, not for a claim that a
  budget is met.
- **For the final choice, yes.** Before the owner accepts a runtime, these must be measured on the quiet gate, interleaved, with 5 runs
  per language and the machine identity recorded:
  1. **Parakeet TDT 0.6B v3 through sherpa-onnx** (STORY-0269). It is the only candidate with a published German WER figure, and it is
     needed to settle the German WER point of STORY-0262, which the ADR criterion requires.
  2. **sherpa-onnx Whisper small int8** (`small-encoder.int8.onnx`, `small-decoder.int8.onnx`, in the same archive). It is the likely
     production precision and the main speed lever. Neither runtime meets the push-to-talk budget at fp32: at RTF about 1.0 a 10-second
     answer takes about 10 seconds.
  3. **A larger German clip set.** Three clips (59 words) cannot separate 1.7% from 5.1% reliably. The clip count is the spike's choice
     and should be set in its story.
  4. **Kokoro** (STORY-0270), to say whether sherpa-onnx also serves speech output. The report says Kokoro runs on ONNX Runtime or
     sherpa-onnx (unverified here). If it does not, the runtime argument for sherpa-onnx weakens.
  5. **An idle or owner-tuned machine** (load under 1), for absolute RTF figures that could support a budget.
- Caveat for the record: `machine-before.txt` (commit 0982dbce) and `quiet/machine-after.txt` (commit e0187334) name different commits.
  The only change to `tools/speech-spike/` between them is the added `sherpa_bench.py` (91 lines). The candle runner `bench.py` did not
  change.

## Consequences
- If the owner accepts sherpa-onnx, STORY-0271 can be written as a Proposed ADR that names the sherpa-onnx native library as a product
  dependency. The workspace would gain a native library and its per-platform packaging. Candle stays for the existing SLM path (ADR 0004).
- If the owner accepts candle, push-to-talk misses its latency budget by about 2x as measured. The owner would have to accept that, or
  wait for an int8 or smaller-model measurement that could change the ranking.
- Neither runtime is measured to meet a push-to-talk budget for a 10-second answer at fp32. This proposal sets no latency budget.
- The German WER point stays open until Parakeet and a larger German set are measured. The ADR must cite its results file for every figure.
- No audio or model file is added to git. Clips and model files stay under `~/.cache/studyfrog-speech-spike/`. The Whisper (MIT),
  Parakeet (CC-BY-4.0) and FLEURS (CC-BY-4.0) licences need attribution in any shipped build; that is not yet checked for the product.
- The issue files, the board and CHANGELOG are not changed by this proposal. Status changes to STORY-0262 and STORY-0271 are for the owner.
