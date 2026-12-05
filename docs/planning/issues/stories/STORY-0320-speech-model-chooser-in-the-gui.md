---
id: STORY-0320
type: story
title: "Let the user choose the speech-to-text model in the GUI, Parakeet recommended, Whisper as alternative and fallback"
status: blocked
resolution: null
priority: high
epic: EPIC-083
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: [docs/decisions/DEC-0035-speech-model-choice-in-the-gui.md, docs/decisions/DEC-0030-speech-runtime-and-models.md, docs/decisions/DEC-0034-whisper-small-int8-for-first-release.md]
commits: []
pull_requests: []
labels: [speech, ui, setup]
estimate: 3
created: 2026-12-05
updated: 2026-12-05
---

# STORY-0320: Let the user choose the speech-to-text model in the GUI, Parakeet recommended, Whisper as alternative and fallback

## User story

As a user setting up speech input, I want to choose between a faster model with a larger download and a smaller slower
one, with each one's trade-offs explained, so that I pick what suits my machine and connection.

## Acceptance criteria

- [ ] First-start setup and settings offer the choice, with Parakeet pre-selected as recommended (DEC-0035).
- [ ] Each option shows the advantages and disadvantages listed in DEC-0035, including the download size.
- [ ] Whisper is used as the fallback when the chosen model cannot load, and the user is told which model is in use.
- [ ] No Parakeet memory figure is shown until it is measured on Windows.
- [ ] No latency budget is stated in the text.

## Notes

Depends on the model download wizard (EPIC-083 follow-up 7). The Parakeet Windows memory measurement is a prerequisite
for the memory line in the text.

## Progress (2026-12-05)

Done: the fallback rule, the stored model names and the chooser text with its tests (`crates/studyfrog-speech/src/choice.rs`, `choice_text.rs`). Not built, and blocked: no speech-to-text runtime or model loader exists in the app (only the Kokoro read-aloud crate), no speech settings are persisted in `app.toml`, the GUI has no speech section in settings or the first-run wizard, and the model download step is EPIC-083 follow-up 7.
