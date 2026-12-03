---
id: STORY-0269
type: story
title: "Spike: Parakeet TDT v3 through sherpa-onnx"
status: done
epic: EPIC-083
parents: ['EPIC-083']
estimate: 3
labels: [m14, docs, slm]
acceptance_criteria:
  - "One named Parakeet TDT v3 model is recorded with its source URL, archive SHA-256, file SHA-256s and licence text, and the licence is checked against the model card"
  - "On the six clips of STORY-0262 (three German, three English), RTF is recorded as a median over 5 runs per language, with the range and the 1-minute load before each run"
  - "Peak resident memory of each run is recorded in KiB from the child process, for the same runs"
  - "German and English WER are recorded as error counts and percent, with the same normalisation as docs/benchmarks/speech-spike-2026-11-30/results.md"
  - "The Parakeet figures sit in the same table as the sherpa-onnx Whisper small and candle rows of STORY-0262, measured in one quiet batch (every run started at a 1-minute load of 2.0 or less, interleaved)"
  - "A written go or no-go states whether Parakeet TDT v3 stays a candidate for the speech runtime ADR (STORY-0271), with the German WER and RTF figures that decide it"
  - "The runtime is the official sherpa-onnx release binary, not a build from source and not a new crate in the workspace (P10 note in the results file)"
  - "No audio and no model file is added to git (git status is clean of them after the run)"
---

## Context
EPIC-083 follow-up 2. STORY-0262 measured Whisper small on sherpa-onnx and on candle on the reference machine (docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md). Under the quiet gate, sherpa-onnx ran at real-time factor (RTF) 0.96 to 0.97 against candle's 1.97 to 2.02, with German WER 5.1% against candle's 1.7% (English equal at 13.0%). Neither runtime meets the push-to-talk budget for a 10-second answer, so a second model family is worth measuring on the same runtime before the ADR (STORY-0271) chooses one.

## Description
- Choose one Parakeet TDT v3 model that handles German, record its source and licence, and run it through the sherpa-onnx CLI used by STORY-0262 (`tools/speech-spike/sherpa_bench.py`, with its gate and WER tools).
- Use the same six FLEURS clips, the same settings where the model allows them (greedy or the runtime's default decoding, forced language where the model takes one), and record each setting that differs from STORY-0262.
- Measure RTF, peak memory and WER as STORY-0262 did, and write the go or no-go for the ADR candidate list.
- Keep the spike outside the product: no dependency in `Cargo.toml`, no new crate, no change to the speech code path.

## Acceptance Criteria
- [x] One named Parakeet TDT v3 model is recorded with its source URL, archive SHA-256, file SHA-256s and licence text, and the licence is checked against the model card
- [x] On the six clips of STORY-0262 (three German, three English), RTF is recorded as a median over 5 runs per language, with the range and the 1-minute load before each run
- [x] Peak resident memory of each run is recorded in KiB from the child process, for the same runs
- [x] German and English WER are recorded as error counts and percent, with the same normalisation as `docs/benchmarks/speech-spike-2026-11-30/results.md`
- [x] The Parakeet figures sit in the same table as the sherpa-onnx Whisper small and candle rows of STORY-0262, measured in one quiet batch (every run started at a 1-minute load of 2.0 or less, interleaved) (`docs/benchmarks/parakeet-spike-2026-12-03/results.md`: 2026-12-03, 30 runs, all at a load of 1.74 to 2.00)
- [x] A written go or no-go states whether Parakeet TDT v3 stays a candidate for the speech runtime ADR (STORY-0271), with the German WER and RTF figures that decide it (go, `DEC-0019`: German RTF 0.098 against 0.577 and 1.052; German WER 6.8 % against 5.1 % and 1.7 %)
- [x] The runtime is the official sherpa-onnx release binary, not a build from source and not a new crate in the workspace (P10 note in the results file)
- [x] No audio and no model file is added to git (`git status` shows none after the run)

## Design Notes
- Benchmark plan (`docs/contributing/BENCHMARKING.md`): record the machine identity with `scripts/bench-machine.sh` before the batch; run the quiet gate before every run and record the 1-minute load and the busy-process count in each run's header; interleave the Parakeet runs with the sherpa-onnx Whisper small and candle runs of the same batch; 5 runs per language; report medians with ranges and the peak RSS. The spike writes its results to `docs/benchmarks/speech-spike-<date>-parakeet/` in the same layout as `speech-spike-2026-12-01-sherpa/`. A run that starts above the gate is discarded and recorded in the log, not re-timed in place.
- Budgets in BENCHMARKING.md are provisional and belong to crates. Speech has no crate yet, so this spike sets no budget; the push-to-talk budget is set by its own feature story.
- Precision is part of the row: fp32 and int8 files are separate rows and are not mixed in one median. int8 is measured only if the model ships it.
- The clips stay in `~/.cache/studyfrog-speech-spike/clips/`, as in STORY-0262. Their hashes are already recorded there.

## Dependencies
- STORY-0262 (the clip set, the sherpa-onnx tool, the quiet-batch rows to compare with). STORY-0262 is `done`; its criteria 1 and 2 are the inputs.
- EPIC-067 (reference machine and benchmark rules).
- Feeds STORY-0271 (ADR: speech runtime), which depends on this story and STORY-0270.

## Open Questions
- Which Parakeet TDT v3 file set (precision, size) is measured first is the spike's choice, recorded in its results file. Nothing here is an owner decision.
