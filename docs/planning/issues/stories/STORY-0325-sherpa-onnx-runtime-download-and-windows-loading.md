---
id: STORY-0325
type: story
title: "Download the sherpa-onnx runtime in the setup wizard and load its libraries on Windows"
status: in-progress
resolution: null
priority: high
epic: EPIC-083
milestone: null
blocked_by: []
blocks: [STORY-0322, STORY-0324]
relates_to: [STORY-0321, STORY-0272]
duplicate_of: null
references: [docs/adr/0016-speech-runtime.md, docs/decisions/DEC-0030-speech-runtime-and-models.md, ATTRIBUTIONS.md, crates/studyfrog-net/src/model_plan.rs, crates/studyfrog-speech/src/stt_run.rs]
commits: []
pull_requests: []
labels: [speech, setup, windows]
estimate: 5
created: 2026-12-06
updated: 2026-12-06
---

# STORY-0325: Download the sherpa-onnx runtime in the setup wizard and load its libraries on Windows

## User story

As a user, I want speech input and read-aloud to work after setup on Windows, without installing anything else by hand.

## Background

Speech needs the sherpa-onnx runtime (ADR 0016), which no download plan provides. The adapter sets only the Linux library
path (`LD_LIBRARY_PATH`), so on Windows the runtime's DLLs may not load, and the failure shows as an empty message
(STORY-0324 agent report). The runtime archive for Windows x64 is `sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2`,
about 25.9 MB (rounded, from GitHub's asset list), licence Apache-2.0 (ATTRIBUTIONS.md, TASK-0336).

## Acceptance criteria

- [ ] The setup wizard offers the sherpa-onnx runtime as a download, with its size, source and Apache-2.0 notice, and
      SHA-256 checked before use (DEC-0037 staging rule).
- [ ] The runtime's executable and libraries are found under the models folder on Windows and Linux, and the adapter
      sets the library path for the platform (`PATH` on Windows, `LD_LIBRARY_PATH` on Linux).
- [ ] A missing or failed runtime shows the reason in the app, not an empty message.
- [ ] The extracted size of the runtime is recorded in ATTRIBUTIONS.md (currently unknown).
- [ ] Tests cover the path setup per platform and the missing-runtime message.
- [ ] The Windows path is checked by hand on the reference machine: a transcription runs end to end, recorded here.

## Notes

- The SHA-256 and size must come from a primary source (the release asset), as TASK-0337 and STORY-0321 did.
- Piper and espeak-ng-data are out of scope (DEC-0031, DEC-0033).
