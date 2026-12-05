---
id: STORY-0322
type: story
title: "Speech-to-text in the app: transcribe push-to-talk audio with the chosen model through sherpa-onnx"
status: in-progress
resolution: null
priority: high
epic: EPIC-083
milestone: null
blocked_by: []
blocks: [STORY-0320]
relates_to: [STORY-0271, STORY-0272, STORY-0321, TASK-0338]
duplicate_of: null
references: [docs/adr/0016-speech-runtime.md, docs/decisions/DEC-0030-speech-runtime-and-models.md, docs/decisions/DEC-0034-whisper-small-int8-for-first-release.md, docs/decisions/DEC-0035-speech-model-choice-in-the-gui.md, crates/studyfrog-speech/src/choice.rs]
commits: []
pull_requests: []
labels: [speech, runtime]
estimate: 8
created: 2026-12-05
updated: 2026-12-05
---

# STORY-0322: Speech-to-text in the app: transcribe push-to-talk audio with the chosen model through sherpa-onnx

## User story

As a learner answering a card aloud, I want my spoken answer turned into text with the model I chose, so that I can check it without typing.

## Background

The app has no speech-to-text code. `studyfrog-speech` covers read-aloud (Kokoro) only, and `studyfrog-ui` does not use
it. Whisper and Parakeet exist only in `tools/speech-spike`. DEC-0030 requires both models to ship, and ADR 0016 sets
the runtime: sherpa-onnx as a child process. The chooser rules (`choice.rs`, STORY-0320) are already on `main`.

## Acceptance criteria

- [ ] A sherpa-onnx speech-to-text adapter runs as a child process, following ADR 0016.
- [ ] The adapter loads the model the user chose (`SpeechModel` from `choice.rs`), or the fallback when the chosen one
      does not load, and reports which model is in use.
- [ ] A push-to-talk recording is transcribed to text, with the model's language handled for German and English.
- [ ] A model whose files are missing gives a clear message and does not crash the app.
- [ ] Transcription runs off the UI thread and the app stays responsive during it.
- [ ] Tests cover the adapter's argument building and the fallback path with stub files, and at least one test
      transcribes a short clip when the model files are present (skipped otherwise, with a logged reason).
- [ ] The latency of a 10-second answer is measured on the reference machine and recorded, without a budget set (DEC-0030).

## Notes

- The model files come from the download step (STORY-0321). Until that lands, the adapter is tested with stub files.
- Parakeet's Windows memory is unmeasured; the adapter must not print a memory figure until it is.
- The RTF figures in `docs/benchmarks/` came from the spike harness. Reuse its invocation, do not copy its scripts.
