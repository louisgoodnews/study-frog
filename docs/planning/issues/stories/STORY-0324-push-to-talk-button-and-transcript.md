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
updated: 2026-12-25
---

# STORY-0324: Push-to-talk button: record while held, transcribe with the chosen model, show the transcript

## User story

As a learner answering a card aloud, I want to hold a button to speak my answer and see it as text, so that I can check what I said.

## Acceptance criteria

- [x] A push-to-talk button is shown where an answer is typed (the card answer field), and it is disabled with a clear
      reason when no speech model is present.
- [x] Holding the button records microphone audio (STORY-0323); releasing it transcribes the recording with the chosen
      model, or the fallback (STORY-0322, DEC-0035).
- [x] The transcript appears in the answer field, and the model in use is shown with it.
- [x] Transcription runs off the UI thread; the app stays responsive while it runs, and a failure shows a message.
- [x] A recording shorter than the minimum is discarded and nothing is transcribed.
- [x] Tests cover the state flow (idle, recording, transcribing, done, failed) with a fake recorder and a fake adapter.
- [ ] The real microphone and a real model are checked by hand on the reference machine, and the result is recorded here.

## Notes

- Depends on the recorder and the adapter, both merged. Windows DLL handling for the sherpa-onnx runtime is not yet
  checked (STORY-0322); if the adapter cannot find its libraries on Windows, this story reports it rather than working
  around it silently.
- No latency budget is set (DEC-0030); the screen must not state one.

## Progress (2026-12-07, Haiku agent on branch `speech-stt-push-to-talk-finish`)

- **Met by code and tests:** the button and its disabled reason (`view/run_card/parts/answer.rs`), the hold and release
  flow (`ptt_state.rs`, `speech_choice/ptt.rs`), the transcript written to the answer field with the model in use named
  under it (`speech_line`), the worker run (`exec_run/answers.rs`), the discard rule (`ptt_perform.rs`), and the state-flow
  tests with fake recorder and adapter (`ptt_flow.rs`, `ptt_perform.rs`).
- **Code fixed today:** the runtime path (see STORY-0325) and the card language (German cards are transcribed in German,
  STORY-0322). The push-to-talk command now carries the language to the worker.
- **Open, owner, on the reference machine (not done):** the real microphone and a real model, run through the app.
  Hold the "Hold to speak" button, say an English sentence and a German one, release, and record the transcript, the
  model named under it, and whether the window stayed responsive. Also check the disabled button with no model present.
  The criterion stays unticked until this is recorded.
- Machine checks (2026-12-07): docs/manual-checks/speech-machine-checks-2026-12-07.md. The owner's manual checks stay open.

## Progress (2026-12-08, Windows machine checks)

- **Machine checks (2026-12-08, Windows):** `rehearse speech press` is refused while no speech model is present, with the same message as the disabled button. Found: a freshly started instance keeps the button disabled until Settings is visited, because the speech probe runs only on navigating to Settings or the wizard (`nav.rs`). Not fixed. Not run: the second instance with no models (empty `STUDYFROG_HOME`), so the disabled button is not yet checked on screen. Status stays in-progress.
- **Run 2 (2026-12-08, later):** the disabled button with no models is checked on screen: `enabled: false`, the message shown, and the press refused. The second instance was started with an empty home. Status stays in-progress for the owner's spoken checks.
- **Fixed (2026-12-08, later):** the speech-model probe now runs when the vault opens (`vault_ui::started`), so the button is enabled after a restart without a visit to Settings. The 2026-12-08 finding above is closed; the live check after a restart with a model present is still to run on screen.

## Progress (2026-12-21)

Progress (2026-12-21): the speech crate's tests pass (see STORY-0323). Open: the hardware checks.

## Progress (2026-12-24, `LODEGO_PROPT-IT`)

- `LangState` is threaded through `crates/studyfrog-ui/src/view/run_card/parts/answer.rs` and `crates/studyfrog-ui/src/speech_choice/ptt.rs`, and `record_fault` / `stt_fault` localise all push-to-talk UI strings and fault messages via the Fluent catalogue (`speech-answer-*`, `speech-ptt-*`, `speech-mic-*`, `speech-stt-*`).
- `crates/studyfrog-ui/src/speech_chooser.rs` dispatches `WizardMsg::OpenAt(Step::Minilm)` to open setup directly at the speech/MiniLM download step when models are missing.
- `studyfrog-speech/tests/stt_bench.rs` (`--release` on `LODEGO_PROPT-IT`, `docs/hardware-profile-windows-ref.md`) measured `ptt_fake_dispatch=1.527 ms` (`skipped real runtime: weights not installed`).
- Criterion 7 remains **unchecked**: live spoken microphone testing with real external `sherpa-onnx` model weights (`%LOCALAPPDATA%\studyfrog\models` absent on this machine) awaits owner hardware and weights.
