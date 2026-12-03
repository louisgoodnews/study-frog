# ADR 0016: Speech runtime for speech-to-text and speech output

- Status: **Proposed** (2026-12-03, not accepted; the owner accepts or rejects this ADR)
- Date: 2026-12-03
- Related: EPIC-083, STORY-0262, STORY-0269, STORY-0270 (not done), STORY-0271, STORY-0272, DEC-0009, DEC-0019

## Context

EPIC-083 asks whether local speech models are practical for StudyFrog. Two runtimes were measured for speech-to-text
on the same six FLEURS clips (three German, three English) under the quiet-load rules of `docs/contributing/BENCHMARKING.md`:

- **candle** (Rust, `candle-core` 0.11, Whisper small f32, default threads). Measured in STORY-0262
  (`docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`, quiet batch) and in the three-runtime batch of 2026-12-03.
- **sherpa-onnx** v2.0.3, official release binary `sherpa-onnx-offline` (Whisper small fp32, 4 threads, and Parakeet
  TDT v3 int8). Measured in STORY-0262 (same results file) and in `docs/benchmarks/parakeet-spike-2026-12-02/results.md`
  and `docs/benchmarks/parakeet-spike-2026-12-03/results.md`.

STORY-0262 found candle a no-go for push-to-talk latency (RTF about 2.0 against about 0.96 for sherpa-onnx on the same
model). STORY-0262 also left the German WER open: sherpa-onnx 5.1 % (3 errors of 59 words) against candle 1.7 % (1 error).
STORY-0269 added Parakeet TDT v3 int8 through sherpa-onnx and measured all three in one interleaved batch on 2026-12-03,
which settles the comparison on a single machine state.

The speech output side (STORY-0270, a German Piper voice; STORY-0272, an English Kokoro voice) is not settled. STORY-0270
is in backlog, blocked on a licence check of the eSpeak-ng data, and has no measurement. STORY-0272 names sherpa-onnx as its runtime.

## Figures

All speech-to-text figures below come from the 2026-12-03 batch (`docs/benchmarks/parakeet-spike-2026-12-03/results.md`,
one machine state, 5 runs per language, medians). The 2026-12-01 quiet batch (`speech-spike-2026-12-01-sherpa/results.md`)
gives the same ranking and is cited for the STORY-0262 figures only.

| Runtime (model, precision) | RTF German | RTF English | Peak RSS German / English | WER German (errors of 59) | WER English (errors of 69) |
|---|---|---|---|---|---|
| candle (Whisper small, f32) | 1.052 | 1.083 | 1.91 GB / 1.91 GB | **1.7 %** (1) | 13.0 % (9) |
| sherpa-onnx (Whisper small, fp32) | 0.577 | 0.561 | 1.75 GB / 1.86 GB | 5.1 % (3) | 13.0 % (9) |
| sherpa-onnx (Parakeet TDT v3, int8) | 0.098 | 0.136 | 1.43 GB / 1.64 GB | 6.8 % (4) | 11.6 % (8) |

The 2026-12-01 quiet batch, for STORY-0262: candle RTF 1.97 (German) and 2.02 (English); sherpa-onnx Whisper small
0.97 and 0.96; candle 1.91 GB peak RSS, sherpa-onnx 1.75 to 1.86 GB. Those rows were measured on a different machine state
(4 logical CPUs, governor `performance`, turbo disabled) and are not in the comparison table above.

Measured on this development machine, not the owner's reference machine. Within the table the figures are comparable; against
other batches they are not.

## Decision (proposed)

1. **Runtime: sherpa-onnx**, the official release binary, not built from source and not a crate in the workspace.
   candle is not chosen for speech-to-text. Its RTF is about twice that of sherpa-onnx on the same model and precision
   (1.05 to 1.08 against 0.56 to 0.58 on 2026-12-03; 2.0 against 0.96 on 2026-12-01), and it has the higher peak memory.
   Neither candle nor sherpa-onnx Whisper small reaches real time, so neither meets a 10-second push-to-talk answer.
   candle stays in the product for the semantic answer comparison (`studyfrog-candle`, MiniLM); this decision concerns speech only.
2. **German WER point (STORY-0262, settled here).** On the same Whisper small model at the same precision, candle has
   1 German error and sherpa-onnx 3, on 59 words. That is a difference of two words, from decoding differences
   (candle decodes greedily without timestamps, sherpa-onnx with its own defaults). It does not decide the runtime, because
   the latency gap is a factor of two and the candle path does not meet the latency bar either. The German accuracy
   is settled by the model choice, not the runtime choice: Whisper small on sherpa-onnx gives 5.1 %, Parakeet TDT v3 int8
   on sherpa-onnx gives 6.8 % at about a sixth of the time (RTF 0.098 against 0.577). Neither is decided here; the choice of model is a follow-up.
3. **Model for the first release: not decided.** The candidates on sherpa-onnx are Whisper small (fp32 or int8 once
   measured) and Parakeet TDT v3 int8. Parakeet's licence is CC-BY-4.0 for the weights (attribution required); Whisper's
   is MIT. The model choice goes to the owner with the next measurement (see Consequences).
4. **Speech output (STORY-0270 and STORY-0272): sherpa-onnx is the planned runtime.** STORY-0272 is written against
   sherpa-onnx. Whether it serves German as well is open: STORY-0270 (Piper through sherpa-onnx) is not measured, so this ADR
   does not say whether one runtime serves both.

## Build versus buy (P10)

- **Bought:** the sherpa-onnx release binary (onnxruntime bundled, no build from source, no system package). The model
  files are downloaded and verified by SHA-256, as in the STORY-0262 and STORY-0269 results files.
- **Built, not yet:** the speech code path in the product. Nothing in the product calls the runtime yet. The
  integration (a child process running `sherpa-onnx-offline`, or a binding) is a later story. A binding would
  add a crate; P10 keeps crates for hard general problems, so the child-process route is the default unless the
  owner decides otherwise.
- **Built in-house:** the review and consent screens, the model-download wizard rules (EPIC-083 follow-up 7), and the
  WER and RTF harness (`tools/speech-spike/`), which is a research tool and not part of the product.
- **Already in the product:** candle (`candle-core`, `candle-nn`, `candle-transformers` through `studyfrog-candle`, which runs a MiniLM
  sentence embedder for the semantic answer comparison). Speech with candle would add a Whisper model path to a dependency that is
  already built, so it adds no new runtime. The speech spike crate (`tools/speech-spike/`) stays outside the workspace.

## Consequences

- **Push-to-talk latency is not met by any measured speech-to-text setup.** Whisper small on sherpa-onnx runs at RTF
  0.56 to 0.58, which is about 6 seconds of decoding for a 10-second answer. Parakeet TDT v3 int8 runs at 0.10 to 0.14, about
  1 to 1.4 seconds. Whether that is within the budget is the owner's decision; no speech budget is set (see STORY-0272 and
  STORY-0269's design notes). This ADR names the gap, it does not set the budget.
- **Next measurement (a follow-up story to be filed, not decided here):** Whisper small int8 through sherpa-onnx, the
  quantised weights already in the release archive, measured on the same interleaved batch. A new run is a new story; this
  ADR takes no new measurement.
- **Missing figures, stated as missing:**
  - Binary size. No results file records the size of the sherpa-onnx runtime or of a candle-based product build.
  - Licence of the sherpa-onnx runtime release. The Parakeet export code is recorded as Apache-2.0; the runtime release
    licence is not recorded in a results file. The candle crate licence is not recorded in a results file either.
  - Speech output (Piper, German): not measured, STORY-0270 is not done.
  - Figures for the product build (memory and latency inside the app) are not measured; only the research spike is.
- **Dependency added to the product:** none yet. Nothing in the product calls a speech runtime (checked: no sherpa-onnx or
  Whisper reference in `crates/`). If the child-process route is chosen, the product takes a dependency on a downloaded
  binary and the model files, not on a crate. candle adds nothing new, because it is already there.
- **Privacy:** the runtime is local and offline once the model files are installed. Audio does not leave the machine
  unless the user opts in (EPIC-083 privacy position). The opt-in cloud handwriting path (STORY-0268) is separate.
- **Second reader:** every figure above matches its results file, checked by a second reader, is still open. It is a
  requirement of STORY-0271 and is recorded in its review note once done.

## Open for the owner

- Accept or reject this ADR, and the runtime choice in item 1.
- Choose the model for the first release (item 3). The recommendation is to wait for the int8 measurement before deciding.
- Set the push-to-talk budget. This ADR does not set one.
- Decide the speech output runtime once STORY-0270 has its licence answer.
