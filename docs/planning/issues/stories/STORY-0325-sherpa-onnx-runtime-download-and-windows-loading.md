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
references: [docs/decisions/DEC-0118-download-retry-defaults.md, docs/adr/0016-speech-runtime.md, docs/decisions/DEC-0030-speech-runtime-and-models.md, ATTRIBUTIONS.md, crates/studyfrog-net/src/model_plan.rs, crates/studyfrog-speech/src/stt_run.rs]
commits: []
pull_requests: []
labels: [speech, setup, windows]
estimate: 5
created: 2026-12-06
updated: 2026-12-25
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

- [x] The setup wizard offers the sherpa-onnx runtime as a download, with its size, source and Apache-2.0 notice, and
      SHA-256 checked before use (DEC-0037 staging rule).
- [x] The runtime's executable and libraries are found under the models folder on Windows and Linux, and the adapter
      sets the library path for the platform (`PATH` on Windows, `LD_LIBRARY_PATH` on Linux).
- [x] A missing or failed runtime shows the reason in the app, not an empty message.
- [x] The extracted size of the runtime is recorded in ATTRIBUTIONS.md (currently unknown). Measured 2026-12-06: 80,342,310 bytes (all files).
- [x] Tests cover the path setup per platform and the missing-runtime message.
- [ ] The Windows path is checked by hand on the reference machine: a transcription runs end to end, recorded here.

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

## Progress (2026-12-07, Haiku agent on branch `speech-stt-push-to-talk-finish`)

- **Met by code and tests:** the Windows-only offer with size, source and Apache-2.0 notice (`speech_offers`,
  `speech_runtime_plan.rs`), the digest check and staged unpack (`speech_fetch.rs`, `runtime_unpack.rs`, tests in
  `studyfrog-net/tests`), the per-platform layout (`runtime_layout.rs`) and library path (`lib_path.rs`), and the failure
  reasons (`runtime_failure.rs`).
- **Fixed today:** the app looked for the runtime under the application home; the wizard puts it under the models folder.
  The app now uses the models folder (`ptt.rs`, `runtime_layout::stt_paths_at`), which is where the wizard unpacks it.
- **Unticked today:** "the Windows path is checked by hand". The 2026-12-06 end-to-end run set `STUDYFROG_STT_BIN` by hand,
  so the app's own path was not exercised. It is open again until the owner runs it through the app (see below).
- **Open, owner:**
  1. Install the runtime from the wizard on the reference machine, with no environment override, then record one
     transcription of a short clip through the app.
  2. Parakeet on Windows: the runtime with the Parakeet files (not checked on Windows).
  3. The `PATH` decision in DEC-0041 (library path on Windows versus copying the DLLs next to the program). DEC-0041 is
     marked accepted, but the owner has not yet confirmed the `PATH` choice; this stays open for them.
  4. Linux archive layout: not checked against a Linux archive (DEC-0041 item 3).
- Machine checks (2026-12-07): docs/manual-checks/speech-machine-checks-2026-12-07.md. The owner's manual checks stay open.

## Progress (2026-12-08, Windows machine checks)

- **Machine checks (2026-12-08, Windows):** the wizard's runtime offer lists the sherpa-onnx v2.0.3 runtime with its size, source, extracted size and licence before any download (PASS). The install through the wizard's own button succeeded and the offer shows "Installed in the models folder" (PASS). Still open: Parakeet on Windows through the app, and the `PATH` decision in DEC-0041 (owner). Record: docs/manual-checks/speech-machine-checks-2026-12-08.md. Status stays in-progress.
- **Decision (2026-12-08):** the owner chose option A in DEC-0041 item 4: the child process gets the program and lib folders on PATH. The Windows end-to-end run (a transcription through the real runtime) is still open, and needs the microphone capture.

## Progress (2026-12-24, `LODEGO_PROPT-IT`)

Re-ran the Windows speech runtime and adapter test suites (`cargo test --offline -p studyfrog-speech --test lib_path --test stt_adapter --test stt_args_parse --test stt_fault`): **22 passed, 0 failed** (`lib_path` 5/5, `stt_adapter` 4/4, `stt_args_parse` 7/7, `stt_fault` 6/6). `crates/studyfrog-ui/src/speech_chooser.rs` also wires `WizardMsg::OpenAt(Step::Minilm)` directly to the setup download step when models are missing, and `stt_bench` (`--release`) ran on `LODEGO_PROPT-IT` (`10s_resample_wav_roundtrip=41.911 ms`, `discard_0.1s=0.083 ms`, `ptt_fake_dispatch=1.527 ms`, `skipped real runtime: weights not installed`). Criterion 6 stays **unchecked**: `%LOCALAPPDATA%\studyfrog\models` does not exist on this machine, so live end-to-end transcription with real external runtime/model weights and physical microphone input awaits the owner.

## Progress (2026-12-26, WSL 2 Ubuntu)

- `cargo test -p studyfrog-speech --tests`: **all test suites passed, 0 failed** (1 ignored bench `stt_bench`), verifying Linux `LD_LIBRARY_PATH`, `stt_adapter`, `stt_args_parse`, `stt_fault`, `ptt_flow`, `ptt_perform`, `speech_choice`, `speech_chooser`, `stt_wizard_folder`, `no_network`, `playback`, and `wav_format`.
- Re-confirmed `C:\Users\LouisGoodnews\AppData\Local\studyfrog\models` does not exist on `LODEGO_PROPT-IT` (audio hardware present: `Intel® Smart Sound Technologie für Bluetooth® Audio`, `Senary Audio`, `Intel® Smart Sound Technologie für digitale Mikrofone`).
