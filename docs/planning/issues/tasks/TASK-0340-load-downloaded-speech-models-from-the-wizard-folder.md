---
id: TASK-0340
type: task
title: "Make the speech-to-text adapter read the folders the wizard downloads speech models into"
status: done
resolution: completed
priority: high
story: STORY-0322
milestone: null
blocked_by: []
blocks: []
relates_to: [STORY-0321, STORY-0322, TASK-0338]
duplicate_of: null
references: [docs/decisions/DEC-0034-whisper-small-int8-for-first-release.md, docs/decisions/DEC-0035-speech-model-choice-in-the-gui.md]
commits: [d720ee61, 922d186c]
pull_requests: []
labels: [speech, wizard]
created: 2026-12-06
updated: 2026-12-06
---

# TASK-0340: Make the speech-to-text adapter read the folders the wizard downloads speech models into

## Description

The wizard's speech downloads (STORY-0321) write each model to `<models folder>/speech/parakeet-tdt-0.6b-v3-int8`
and `<models folder>/speech/whisper-small-int8`. The speech-to-text adapter (STORY-0322) looked for the files under
`<models root>/parakeet-tdt-v3-int8` and `<models root>/whisper-small-int8`, so a downloaded model was never found.

The adapter's model folder now comes from the same names the wizard's plans use (`model_folder` in
`studyfrog-speech`). A test writes each wizard plan's files into the models folder and checks the presence check.
No download code is added.

## Definition of done

- [ ] The adapter's model folder equals the folder the wizard's speech plan names
- [ ] A test shows that a model written to the wizard's folder is found by `files_present`
- [ ] `cargo test -p studyfrog-speech -p studyfrog-net` passes

## Resolution

Pending.

## Notes

The chooser GUI (STORY-0320) is out of scope. The adapter is not yet constructed by the application; that wiring
is separate.
