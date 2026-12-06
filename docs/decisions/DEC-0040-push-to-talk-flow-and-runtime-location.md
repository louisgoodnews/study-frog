# DEC-0040: The push-to-talk state flow is pure and sits in `studyfrog-speech`; the runtime is looked for under the app home

- **Status:** accepted
- **Date:** 2026-12-06
- **Decided by:** the implementer of STORY-0324, under DEC-0035 and DEC-0036
- **Research:** the implementation of STORY-0324 (`crates/studyfrog-speech/src/ptt_state.rs`, `ptt_perform.rs`, `ptt_mic.rs`, `crates/studyfrog-ui/src/speech_choice/ptt.rs`)
- **Items affected:** STORY-0324, STORY-0322, STORY-0323, DEC-0035, DEC-0036
- **ADR:** none

## Decision

1. **Where the flow lives.** The button's states (idle, recording, transcribing, done, too short, failed) and its transitions are plain data and a pure function, `studyfrog_speech::ptt_state::next`. The recorder and the adapter are two traits (`ptt_perform::Recorder`, `Transcriber`), and `perform` runs one command against them. The speech crate has no GUI dependency, so the tests run with fake recorders and adapters. The egui drawing and the glue to the app live in `studyfrog-ui`.
2. **Where the work runs.** The app's existing pattern is kept: the view emits a message, `update` moves the state and returns an effect, and the runtime thread performs the effect and returns a message. The transcription therefore runs on the runtime thread, not the UI thread. The microphone recording runs on its own thread (`record_in_background`); its stop signal is held in one static slot between the press and the release.
3. **Too short.** A recording under 0.2 s is discarded by the recorder and is never handed to the adapter. The button shows that nothing was transcribed.
4. **Where the runtime is looked for.** *(Superseded in part by DEC-0041: the runtime sits under the models folder, not the app home.)* The recognizer binary is expected at `<app home>/speech/sherpa-onnx/bin/sherpa-onnx-offline` (`.exe` on Windows), its libraries at `<app home>/speech/sherpa-onnx/lib`, and the models at the models folder. No download plan provides the runtime yet. When it is missing, the adapter's start error is shown as the failure message; nothing is worked around.
5. **Language.** The adapter is given English. Parakeet detects the language itself; Whisper takes the code.

## Consequences

- A transcript replaces the text of the answer field, and the line under the button names the model in use, with the fallback reason when it applied. The user can edit the text before submitting.
- The button is disabled, with the reason, when no speech model is present (the chooser's rule, DEC-0035).
- The transcription blocks the runtime thread while it runs, so other effects queue behind it. This is accepted for the first version and is to be measured on the reference machine before it is changed.
- On Windows the adapter still sets `LD_LIBRARY_PATH`, which the Windows loader ignores. A runtime that needs its DLLs on `PATH` fails until the Windows DLL handling is decided (STORY-0322 notes).
