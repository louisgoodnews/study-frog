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
- [x] The extracted size of the runtime is recorded in ATTRIBUTIONS.md (currently unknown). Measured 2026-12-06: 80,342,310 bytes (all files).
- [ ] Tests cover the path setup per platform and the missing-runtime message.
- [x] The Windows path is checked by hand on the reference machine: a transcription runs end to end, recorded here.

## Notes

- The SHA-256 and size must come from a primary source (the release asset), as TASK-0337 and STORY-0321 did.
- Piper and espeak-ng-data are out of scope (DEC-0031, DEC-0033).
- Manual check, 2026-12-06, Windows 11 reference machine:
  - Archive downloaded from the v2.0.3 release: 27,162,680 bytes, SHA-256 `dd1eea0b...0156d5` matches the plan.
  - Unpacked to a scratch folder (`tar -xjf`). Layout: `<top folder>/bin` holds `sherpa-onnx-offline.exe`,
    `onnxruntime.dll`, `onnxruntime_providers_shared.dll`, `sherpa-onnx-c-api.dll`; `<top folder>/lib` holds the same DLLs
    plus `.lib` files; `include/` holds the headers. Extracted size: 80,342,310 bytes (all files).
  - End to end: `cargo test -p studyfrog-speech --test stt_clip -- --nocapture` ran (not skipped) with
    `STUDYFROG_STT_BIN` set to `bin/sherpa-onnx-offline.exe`, the models root set to the app models folder, and a clip.
    Result: `speech-to-text clip ran with Whisper (fallback: true)`, test passed in 5.56 s. Parakeet files are absent, so
    Whisper was the fallback.
  - Transcript (direct run of the same binary with the Whisper small int8 files): "When you call the meone who is
    thousands of milles are very you are using our satellite". The clip was a Windows speech-synthesis (SAPI) WAV, 16 kHz
    mono, of the known sentence "When you call someone who is thousands of miles away, you are using a satellite." The
    transcript is not an exact match. The FLEURS clips from the spike are not on this machine, so no FLEURS clip was used.
  - Recorded only the Whisper runtime path. The Parakeet path on Windows is unchecked.

- Machine checks (2026-12-07): docs/manual-checks/speech-machine-checks-2026-12-07.md. The owner's manual checks stay open.
