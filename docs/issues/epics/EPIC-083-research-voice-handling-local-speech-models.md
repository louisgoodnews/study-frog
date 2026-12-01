---
id: EPIC-083
type: epic
title: "Research into voice handling: local models for speech comprehension and emission"
status: backlog
parents: []
labels: [m14, docs, slm]
acceptance_criteria:
  - 'A research note in docs/research/ compares local speech-to-text (speech comprehension) and text-to-speech (speech emission) models on accuracy for the target languages, model size, memory, latency on the owner''s machine, licence and offline use (latency and memory measured for Whisper small on candle by STORY-0262; other models not yet)'
  - 'The note states the privacy position: audio never leaves the machine unless the user opts in, with the same provider rules as the assistant'
  - 'A build-versus-buy comparison (P10) records which parts are built on an existing runtime crate and which are not, with the reason'
  - 'A strategy sets out where voice fits: spoken answers in rehearsal, reading cards aloud, dictating notes; with the failure behaviour (no model installed, no microphone)'
  - 'Follow-up stories for the adopted parts are listed under Decisions, each with its acceptance criteria and a benchmark plan under docs/contributing/BENCHMARKING.md'
---

## Context
StudyFrog has a local model path (the assistant and the classroom run on Ollama-style local servers) and a first-run wizard that offers optional model downloads. Voice would let a learner answer aloud and hear cards read back, which matters for auditory learners (EPIC-082) and for accessibility. It also has cost: speech models are large and slow on modest hardware, so the research has to decide whether local voice is practical at all.

## Description
- Survey local speech-to-text and text-to-speech models and runtimes, with measurements on the owner's reference machine (see EPIC-067 for the machine and its identity).
- Decide the privacy and consent model before any capture is built.
- Compare building the speech path on an existing runtime against a simpler approach (system speech APIs, where available, as an optional layer).
- Plan the first use: spoken answers in rehearsal, graded by the existing choice and typed-answer rules (EPIC-072 and the rehearsal grading).

## Acceptance Criteria
- [ ] A research note compares local speech models on accuracy, size, memory, latency, licence and offline use (latency and memory: Whisper small on candle measured by STORY-0262, not yet the other models)
- [x] The privacy and consent position is stated
- [x] A build-versus-buy comparison is recorded (P10)
- [x] A strategy sets out where voice fits and how failures are handled
- [x] Follow-up stories are listed under Decisions, each with a benchmark plan

## Design Notes
- Speech models are a hard general problem; a runtime crate is acceptable per P10, and the choice is recorded in the note.
- Model downloads follow the wizard's rules (size and source shown, a click, checksums, retry).

## Dependencies
- Not blocked (corrected 2026-11-30). The earlier blocker said the measurements were not possible from the container. This machine is the reference machine named in ADR 0014 (Intel Core i5-10210U, 8 logical CPUs), so story 1 below can run here. It needs the model downloads and a `bench-speech` script, which do not exist yet. Nothing has been measured for this epic.
- EPIC-067 (the reference machine and benchmark rules) for any latency figure.

## Decisions
- **2026-11-29 research note (`docs/research/voice-local-models-report.md`).** Recommended: Whisper for speech-to-text
  and Kokoro (Apache-2.0, German fine-tune to confirm) for speech output, through one runtime to be chosen by prototype
  (candle first, sherpa-onnx as the alternative). Piper is not the default: its engine is GPL-3.0 and its upstream repo is
  archived. Voice is push-to-talk only in the first release, and every failure falls back to text. Latency and memory on
  the reference machine are not yet measured; criterion 1 stays open until story 1 below runs.
- **2026-11-30 spike (`STORY-0262`, `docs/benchmarks/speech-spike-2026-11-30/results.md`).** Whisper small on candle, CPU,
  on the reference machine (not idle: load 6 to 36, governor `powersave`). Peak RSS 1.91 GB. Real-time factor median 1.98
  (German, 5 runs) and 1.55 (English, 5 runs), so a 10-second answer takes about 13 to 20 seconds. WER 1.7% (German) and 13.0%
  (English) on 3 FLEURS clips per language, a small indication only. Candle is a no-go for push-to-talk latency as measured;
  sherpa-onnx is not yet measured. Criterion 1 stays open: the note still has to compare the other models, and only Whisper small
  has numbers.
- **2026-12-01 sherpa-onnx against candle (`STORY-0262`, `docs/benchmarks/speech-spike-2026-12-01-sherpa/results.md`).** Same six FLEURS clips, same machine state (4 logical CPUs, SMT off, governor `performance`), 5 runs per language. sherpa-onnx v2.0.3 official release with the fp32 `sherpa-onnx-whisper-small` model: RTF median 4.1 (German, 1 thread), 5.6 (English, 1 thread), 4.7 and 6.5 at 4 threads; WER 5.1% (German) and 13.0% (English). Candle re-run in the same state: RTF median 7.9 (German) and 3.0 (English); WER 1.7% and 13.0%. Load was 9 to 36 for every run (the 30-minute wait did not reach a quiet machine), so the figures are contended and the two runtimes were not measured at the same load. **Provisional go or no-go: candle stays the runtime** (no trustworthy speed advantage for sherpa-onnx, higher German WER); neither runtime meets the push-to-talk budget under this load. Not verified: the verdict waits for one quiet-machine batch of both runtimes. The ADR (follow-up 4) is blocked on that batch.
- Follow-up stories (proposed; issue files not yet created). Each needs its own acceptance criteria and the benchmark plan
  is in `docs/contributing/BENCHMARKING.md` terms:
  1. **Spike: local Whisper on the reference machine.** Acceptance: real-time factor, peak memory and German and English
     WER on a fixed clip set, with the machine identity recorded; a go or no-go on candle against sherpa-onnx.
     Benchmark: a `bench-speech` script that records the machine (as `bench-machine.sh` does), 5 runs per case.
  2. **Spike: Parakeet TDT v3 through sherpa-onnx.** Acceptance: the same measures as story 1; one named German model.
  3. **Spike: German Kokoro voice.** Acceptance: one named voice with its own licence checked and a measured real-time factor.
  4. **ADR: speech runtime.** Candle against sherpa-onnx, after stories 1 to 3.
  5. **Feature: push-to-talk spoken answer in rehearsal.** Acceptance: each failure row of the report (section 8.2) has a
     test; no audio file is written; no network call with default settings. Benchmark: key release to transcript shown,
     against the budget set by story 1.
  6. **Feature: read cards aloud (TTS only).** Acceptance: spoken within the budget set by story 3; playback can be stopped.
  7. **Settings and consent.** Speech model download under the wizard rules (size, source, SHA-256, retry) and the
     remote-provider consent switch if a remote speech service is ever added.

## Open Questions
- Resolved 2026-11-29 by the owner: German, then English.
- Is an always-listening mode in scope, or only push-to-talk?
