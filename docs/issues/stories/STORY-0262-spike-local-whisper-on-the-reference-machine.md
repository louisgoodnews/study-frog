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
- Criterion 2 is open. Measured (`docs/benchmarks/speech-spike-2026-11-30/results.md`): candle Whisper small, CPU, peak RSS
  1.91 GB, real-time factor 1.98 (German, median of 5) and 1.55 (English, median of 5), WER 1.7% (German) and 13.0% (English)
  on 3 clips each. Candle is therefore a no-go for interactive push-to-talk on this machine as it stands. No sherpa-onnx
  run has been made, so the comparison that criterion 2 asks for is not done, and the story stays `in_progress`.
- Whether to measure sherpa-onnx here, or accept the candle result as the go or no-go for the ADR (EPIC-083 follow-up 4).
