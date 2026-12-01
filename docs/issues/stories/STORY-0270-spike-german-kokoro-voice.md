---
id: STORY-0270
type: story
title: "Spike: German Kokoro voice"
status: backlog
epic: EPIC-083
parents: ['EPIC-083']
estimate: 3
labels: [m14, docs, slm]
acceptance_criteria:
  - "One named Kokoro voice is recorded with its voice id, model version, source URL and SHA-256 of each file, and its licence and any German fine-tune's licence are checked and recorded as found, with the URL of each licence text"
  - "The recorded licence permits offline local use in the product; if it does not, or is unclear, the result is a no-go and the question goes to the owner, not decided by the spike"
  - "Real-time factor is recorded as a median over 5 runs for a fixed German text (five sentences of 10 to 15 words, written into the results file), with the range and the 1-minute load before each run, measured in the quiet batch (every run started at a 1-minute load of 2.0 or less)"
  - "Peak resident memory of each run is recorded in KiB from the child process"
  - "The generated WAV files are written outside git, and their sample rate, channel count and duration are recorded"
  - "A listening check by the owner is recorded as pass or fail for each of the five sentences; no automatic quality score is reported as a result"
  - "The runtime is the same sherpa-onnx release as STORY-0262 and STORY-0269, or the results file records why it is not, and a no-go is written if Kokoro does not run on it"
  - "The time to first audio for a card is not claimed: the results file states it is not measured, and the read-aloud budget is left to its feature story"
---

## Context
EPIC-083 follow-up 3. The research note (`docs/research/voice-local-models-report.md`) recommends Kokoro for speech output, with Apache-2.0 as the licence of the base model and a German fine-tune still to be confirmed. Piper is not the default because its engine is GPL-3.0 and its upstream repository is archived. No speech output has been measured on the reference machine. Read-aloud (EPIC-083 follow-up 6) needs a voice whose speed is known before a budget is set for it.

## Description
- Pick one Kokoro voice that speaks German, check the licence of the model, the voice and any German fine-tune, and record each source.
- Run it on a fixed German text through the same runtime as the speech-to-text spikes, so the ADR (STORY-0271) compares one runtime.
- Measure real-time factor (synthesis time divided by audio duration) and peak memory, and have the owner listen to the output for intelligibility.
- Write a go or no-go for read-aloud on the reference machine: speed and licence only. Choosing the product voice is an owner decision.

## Acceptance Criteria
- [ ] One named Kokoro voice is recorded with its voice id, model version, source URL and SHA-256 of each file, and its licence and any German fine-tune's licence are checked and recorded as found, with the URL of each licence text
- [ ] The recorded licence permits offline local use in the product; if it does not, or is unclear, the result is a no-go and the question goes to the owner, not decided by the spike
- [ ] Real-time factor is recorded as a median over 5 runs for a fixed German text (five sentences of 10 to 15 words, written into the results file), with the range and the 1-minute load before each run, measured in the quiet batch (every run started at a 1-minute load of 2.0 or less)
- [ ] Peak resident memory of each run is recorded in KiB from the child process
- [ ] The generated WAV files are written outside git, and their sample rate, channel count and duration are recorded
- [ ] A listening check by the owner is recorded as pass or fail for each of the five sentences; no automatic quality score is reported as a result
- [ ] The runtime is the same sherpa-onnx release as STORY-0262 and STORY-0269, or the results file records why it is not, and a no-go is written if Kokoro does not run on it
- [ ] The time to first audio for a card is not claimed: the results file states it is not measured, and the read-aloud budget is left to its feature story

## Design Notes
- Benchmark plan (`docs/contributing/BENCHMARKING.md`): the same batch rules as STORY-0269: machine identity from `scripts/bench-machine.sh` before the batch, the quiet gate before every run, 5 runs, the load and busy count in each header, medians with ranges, results under `docs/benchmarks/speech-spike-<date>-kokoro/`. The text is fixed so that runs are comparable; the duration of the output is the denominator, so a longer output does not make a run look faster.
- Speech output has no budget in BENCHMARKING.md yet. This spike records figures; it sets none.
- A German fine-tune and the base model may have different licences. Both are recorded, and the stricter one governs the go or no-go.
- Model files and WAV output stay outside git, as the spike clips do.

## Dependencies
- EPIC-083 (research note and privacy position).
- STORY-0262 (the runtime, the quiet-batch method and the machine rules). STORY-0262 is `in_progress`.
- EPIC-067 (reference machine and benchmark rules).
- Feeds STORY-0271 (ADR: speech runtime), which depends on this story and STORY-0269.

## Open Questions
- The German fine-tune's licence, if it differs from the base model, is an input to the go or no-go and is recorded as found. If that licence is unclear, it is an owner question; the spike does not decide it.
