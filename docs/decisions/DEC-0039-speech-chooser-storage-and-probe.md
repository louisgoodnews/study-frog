# DEC-0039: The speech model choice is stored as a name in `app.toml`, and the files are probed when the settings screen opens

- **Status:** accepted
- **Date:** 2026-12-06
- **Decided by:** the implementer of STORY-0320, under DEC-0035
- **Research:** the implementation of STORY-0320 (`crates/studyfrog-speech/src/choice.rs`, `crates/studyfrog-config/src/app_lines.rs`, `crates/studyfrog-ui/src/speech_chooser.rs`)
- **Items affected:** STORY-0320, DEC-0035, DEC-0038
- **ADR:** none

## Decision

1. **Storage.** The chosen model is saved in `app.toml` as `speech_model = "<stable name>"` (the names of `studyfrog_speech::choice::model_name`). It is absent when nothing is chosen, and the recommended model is then used. `studyfrog-core` and `studyfrog-config` keep the name as text, so they do not depend on the speech crate and its audio dependencies. The UI converts it with `chosen_from`, which falls back to Parakeet for an unknown name.
2. **Presence.** The fallback decision uses the presence check of `stt_model::present_in` (every file a model needs is in its folder under the models folder). The setup wizard's probe finds the present models and keeps them in the wizard state. The settings screen reads the same state.
3. **When the files are probed.** Opening the settings screen probes the files, and so does each speech download the wizard finishes. The chooser draws from the last probe and does no file access while it draws.

## Consequences

- The fallback is decided each time the chooser is drawn from the chosen name and the last probe. It is never a silent switch: the line under the options names the model in use.
- An unknown stored name is treated as not chosen, without an error. The `app.toml` parser does not reject it.
- The chooser is one module at the crate root of `studyfrog-ui` (`speech_chooser.rs`), with the pure selection in `speech_choice.rs`.
