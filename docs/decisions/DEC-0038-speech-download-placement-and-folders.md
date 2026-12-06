# DEC-0038: Speech model downloads sit on the MiniLM wizard step, in `speech/` folders under the models folder

- **Status:** accepted
- **Date:** 2026-12-06
- **Decided by:** the owner, recorded by the coordinator
- **Research:** the implementation of STORY-0321 (`crates/studyfrog-net/src/speech_plan.rs`, `speech_stt_plan.rs`)
- **Items affected:** STORY-0321, STORY-0322, STORY-0320, DEC-0030, DEC-0035
- **ADR:** none

## Decision

1. **Placement.** The speech-model offers appear in a "Speech models" section of the existing MiniLM wizard step, not
   in a new step. The step flow lives in `studyfrog-config`, which is at its baseline ceiling, so a new step is deferred
   until that ceiling can shrink.
2. **Folders.** Each speech model is stored in its own folder under the models folder:
   - `speech/parakeet-tdt-0.6b-v3-int8`
   - `speech/whisper-small-int8`
   - `speech/kokoro-en`
3. **Each offer shows** its title, source, size, licence and a click-to-download button. Nothing downloads without a click.

## Consequences

- The speech-to-text adapter (STORY-0322) finds a model by its folder name under `speech/`. Its model root must match
  this layout.
- The step is shared with the MiniLM model. A later split of the wizard flow may move the speech section to its own step.
- Piper is not offered until its licence step is settled (DEC-0033 settles the credit notice; the download is a later story).
