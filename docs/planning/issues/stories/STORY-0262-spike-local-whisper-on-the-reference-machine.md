---
id: STORY-0262
type: story
title: "Spike: local Whisper on the reference machine"
status: done
resolution: completed
priority: medium
epic: EPIC-083
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [99b73d42, 41756f17, e0187334, cd95b313, e59746f0, b08f4f5e, 376091c6]
pull_requests: []
labels: [m14, docs, slm]
estimate: 3
created: 2026-11-30
updated: 2026-12-02
---

# STORY-0262: Spike: local Whisper on the reference machine

## User story

- Build and run Whisper (`openai/whisper-small`, multilingual, MIT) on the candle CPU path, as a standalone tool under
  `tools/speech-spike/` (not a workspace member, no product dependency).
- Measure real-time factor and peak resident memory for one German and one English clip set (3 clips each), 5 runs per
  language, on the machine recorded by `scripts/bench-machine.sh`.
- Compute WER against the FLEURS reference transcripts for the same clips.
- Record the model and clip sources with SHA-256, and state the go or no-go on candle against sherpa-onnx.

## Acceptance criteria

- [x] Real-time factor, peak memory and German and English WER on a fixed clip set, with the machine identity recorded
- [x] A go or no-go on candle against sherpa-onnx

## Resolution

### Review status (2026-12-02)

Closed as `done`: both acceptance criteria are verified and ticked with evidence (`docs/benchmarks/speech-spike-2026-11-30/results.md` and `docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`, with raw quiet-batch run logs in `docs/benchmarks/speech-spike-2026-12-01-sherpa/quiet/`), and the go/no-go decision (`DEC-0009`: no-go for candle, sherpa-onnx candidate) is recorded. Parent `EPIC-083` remains open (`backlog`) until its remaining follow-up stories (`STORY-0269`, `STORY-0270`, `STORY-0271`, `STORY-0272`) and unfiled follow-ups are completed.

## Notes

### Context

EPIC-083 (research into local speech models) recommends Whisper for speech-to-text and leaves the runtime to be chosen by
prototype: candle first, sherpa-onnx as the alternative. Nothing has been measured on the owner's reference machine
(ADR 0014: Intel Core i5-10210U, 8 logical CPUs). This is follow-up 1 of EPIC-083's Decisions list, and the numbers
decide the push-to-talk budget (follow-up 5) and whether Parakeet or Kokoro spikes (follow-ups 2 and 3) are worth running.

### Design Notes

- The standalone tool keeps `unsafe` out (the model is read into memory, not memory-mapped) and depends on candle 0.11 at
  the same version as the workspace, without changing the workspace dependencies.
- The benchmark plan in EPIC-083 names a `bench-speech` script. This spike runs the tool through a small wrapper with
  `bench-machine.sh` for the identity; the wrapper is the spike's, not a product script.
- Real-time factor is processing time (mel, encoder and greedy decoding, model load excluded) divided by audio duration.
- Clips and model files are kept outside the repository (`~/.cache/studyfrog-speech-spike/`): the FLEURS audio is CC-BY-4.0
  and was not redistributed here.

### Dependencies

- EPIC-083 (research), EPIC-067 (reference machine and benchmark rules).

### Open Questions

- Criterion 2 is verified on the quiet-machine batch (`docs/benchmarks/speech-spike-2026-12-01-sherpa/quiet/`): candle and
  sherpa-onnx v2.0.3 Whisper small (fp32) on the same six clips, interleaved, 5 runs per language, every run started at a
  1-minute load of 1.70 to 1.99. RTF medians: candle 1.97 (German) and 2.02 (English); sherpa-onnx 0.97 (German) and 0.96
  (English). WER: candle 1.7% and 13.0%; sherpa-onnx 5.1% and 13.0%.
- Go or no-go: no-go for candle as the push-to-talk runtime (about twice the time of sherpa-onnx on the same clips and load,
  higher peak memory). sherpa-onnx is the candidate for the ADR (EPIC-083 follow-up 4), with its German WER as the open point.
  Neither runtime meets the push-to-talk budget for a 10-second answer; int8 weights are not measured.
- The earlier contended batch (load 9 to 36) is kept in the same results file as a record.
