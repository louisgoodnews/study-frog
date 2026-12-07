---
id: STORY-0324
type: story
title: "Push-to-talk button: record while held, transcribe with the chosen model, show the transcript"
status: in-progress
resolution: null
priority: high
epic: EPIC-083
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0322, STORY-0323, STORY-0320, STORY-0321]
duplicate_of: null
references: [crates/studyfrog-speech/src/stt_run.rs, crates/studyfrog-speech/src/stt_background.rs, crates/studyfrog-speech/src/record_background.rs, crates/studyfrog-speech/src/ptt_state.rs, docs/decisions/DEC-0035-speech-model-choice-in-the-gui.md, docs/decisions/DEC-0040-push-to-talk-flow-and-runtime-location.md]
commits: []
pull_requests: []
labels: [speech, ui]
estimate: 5
created: 2026-12-06
updated: 2026-12-06
---

# STORY-0324: Push-to-talk button: record while held, transcribe with the chosen model, show the transcript

## User story

As a learner answering a card aloud, I want to hold a button to speak my answer and see it as text, so that I can check what I said.

## Acceptance criteria

- [ ] A push-to-talk button is shown where an answer is typed (the card answer field), and it is disabled with a clear
      reason when no speech model is present.
- [ ] Holding the button records microphone audio (STORY-0323); releasing it transcribes the recording with the chosen
      model, or the fallback (STORY-0322, DEC-0035).
- [ ] The transcript appears in the answer field, and the model in use is shown with it.
- [ ] Transcription runs off the UI thread; the app stays responsive while it runs, and a failure shows a message.
- [ ] A recording shorter than the minimum is discarded and nothing is transcribed.
- [ ] Tests cover the state flow (idle, recording, transcribing, done, failed) with a fake recorder and a fake adapter.
- [ ] The real microphone and a real model are checked by hand on the reference machine, and the result is recorded here.

## Notes

- Depends on the recorder and the adapter, both merged. Windows DLL handling for the sherpa-onnx runtime is not yet
  checked (STORY-0322); if the adapter cannot find its libraries on Windows, this story reports it rather than working
  around it silently.
- No latency budget is set (DEC-0030); the screen must not state one.

- Machine checks (2026-12-07): docs/manual-checks/speech-machine-checks-2026-12-07.md. The owner's manual checks stay open.
