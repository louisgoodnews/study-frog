---
id: STORY-0262
type: story
title: "Spike: local Whisper on the reference machine"
status: in_progress
epic: EPIC-083
parents: ['EPIC-083']
estimate: 3
labels: [m14, docs, slm]
acceptance_criteria:
  - "Real-time factor, peak memory and German and English WER on a fixed clip set, with the machine identity recorded"
  - "A go or no-go on candle against sherpa-onnx"
---

## Context
EPIC-083 (research into local speech models) recommends Whisper for speech-to-text and leaves the runtime to be chosen by
prototype: candle first, sherpa-onnx as the alternative. Nothing has been measured on the owner's reference machine
(ADR 0014: Intel Core i5-10210U, 8 logical CPUs). This is follow-up 1 of EPIC-083's Decisions list, and the numbers
decide the push-to-talk budget (follow-up 5) and whether Parakeet or Kokoro spikes (follow-ups 2 and 3) are worth running.

## Description
- Build and run Whisper (`openai/whisper-small`, multilingual, MIT) on the candle CPU path, as a standalone tool under
  `tools/speech-spike/` (not a workspace member, no product dependency).
- Measure real-time factor and peak resident memory for one German and one English clip set (3 clips each), 5 runs per
  language, on the machine recorded by `scripts/bench-machine.sh`.
- Compute WER against the FLEURS reference transcripts for the same clips.
- Record the model and clip sources with SHA-256, and state the go or no-go on candle against sherpa-onnx.

## Acceptance Criteria
- [x] Real-time factor, peak memory and German and English WER on a fixed clip set, with the machine identity recorded
- [ ] A go or no-go on candle against sherpa-onnx

## Design Notes
- The standalone tool keeps `unsafe` out (the model is read into memory, not memory-mapped) and depends on candle 0.11 at
  the same version as the workspace, without changing the workspace dependencies.
- The benchmark plan in EPIC-083 names a `bench-speech` script. This spike runs the tool through a small wrapper with
  `bench-machine.sh` for the identity; the wrapper is the spike's, not a product script.
- Real-time factor is processing time (mel, encoder and greedy decoding, model load excluded) divided by audio duration.
- Clips and model files are kept outside the repository (`~/.cache/studyfrog-speech-spike/`): the FLEURS audio is CC-BY-4.0
  and was not redistributed here.

## Dependencies
- EPIC-083 (research), EPIC-067 (reference machine and benchmark rules).

## Open Questions
- Criterion 2 is open and stays unticked. Both runtimes are now measured on the same six clips, with the same
  machine state (SMT off, 4 logical CPUs, governor `performance`, turbo off), in
  `docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`: sherpa-onnx v2.0.3 Whisper small (fp32, the official
  release model, SHA-256 in the results) at 1 and 4 threads, and candle re-run under the same state. The machine was not quiet:
  load 9 to 36 for every run, after the 30-minute wait. The contended RTF medians are: candle German 7.9, English 3.0;
  sherpa-onnx German 4.1 (1 thread) and 4.7 (4 threads), English 5.6 and 6.5. WER: candle 1.7% (German), 13.0% (English);
  sherpa-onnx 5.1% (German), 13.0% (English).
- Provisional go or no-go: candle stays the runtime, because sherpa-onnx shows no trustworthy speed advantage and a higher
  German WER. Neither runtime meets the push-to-talk budget under this load. The decision is not verified, so the story stays
  `in_progress`.
- Missing for criterion 2: one quiet-machine batch of both runtimes (load 2 or below for every run), then the verdict in
  EPIC-083's Decisions and the ADR (EPIC-083 follow-up 4).
