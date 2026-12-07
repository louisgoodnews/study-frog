# Speech machine checks, 2026-12-07 (Windows 11 reference machine)

Scope: the part of the manual checks for STORY-0322, STORY-0323, STORY-0324 and STORY-0325 that this machine can run
without a person speaking, listening, or pressing a real button. The owner's checks stay open. No story status changed.

Model and runtime files are under the app home (`C:\Users\LouisGoodnews\.local\share\studyfrog\models\speech\`) and the
runtime is unpacked in a scratch folder. None of them is in git. No audio file is committed.

Outside the repo: the runtime archive was fetched with `Invoke-WebRequest` (one attempt) and the same URL and digest as
`crates/studyfrog-net/src/speech_runtime_plan.rs`. The Parakeet files were fetched from the URLs in
`crates/studyfrog-net/src/speech_stt_plan.rs` with `curl` (resumable, retried), each checked by size and SHA-256 before it
was renamed out of `.part`. Neither download used the setup wizard's own button, so the wizard path is still an owner check.

## Inputs

| File | Bytes | SHA-256 | Result |
| --- | --- | --- | --- |
| `sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2` (scratch) | 27,162,680 | `dd1eea0b1f88733aefebd8397412b7f17d00fa1d44140f4c69d11f060c0156d5` | matches plan and DEC-0041 |
| `whisper-small-int8/small-encoder.int8.onnx` (app home) | 112,442,483 | `4cbe7b22fa9026b843b60a68640c747de05bafb1a11b57edc0e66c232d9f33a9` | matches `speech_stt_plan.rs` |
| `whisper-small-int8/small-decoder.int8.onnx` | 262,226,114 | `acad50b5c782696e91b55914cc5ab4f756f1532f76e22aa6fc615f39fb69a8ee` | matches |
| `whisper-small-int8/small-tokens.txt` | 816,730 | `b34b360dbb493e781e479794586d661700670d65564001f23024971d1f2fa126` | matches |
| `parakeet-tdt-0.6b-v3-int8/encoder.int8.onnx` | 652,282,294 | `1afbe69c1ffdabee94755f42e4daf1d93549131a3da11356bda84fcef0f2c479` | downloaded now, matches plan |
| `parakeet-tdt-0.6b-v3-int8/decoder.int8.onnx` | 11,845,274 | `0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5` | downloaded now, matches plan |
| `parakeet-tdt-0.6b-v3-int8/joiner.int8.onnx` | 6,355,277 | `cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98` | downloaded now, matches plan |
| `parakeet-tdt-0.6b-v3-int8/tokens.txt` | 93,939 | `d58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d` | matches plan |
| SAPI clip `sapi-fox-16k-mono.wav` (scratch) | 218,286 | `83E14EECDDA64CB5313CBB3F4647A21C23A404270420C5FED71CE29885412914` | generated here |
| SAPI clip `sapi-answer-10s-16k-mono.wav` (scratch) | 323,566 | `77C7421087E5866BB22CA6C4650C750C9FD8F38E0FB6B8391527D4105660AE05` | generated here, 10.11 s |

Clip source: no Kokoro model is in the app home, and the runtime archive has no test WAVs. Both clips were made with
Windows speech synthesis (`System.Speech`), 16 kHz mono 16-bit, from sentences typed for this check. The fox sentence is
"The quick brown fox jumps over the lazy dog. Please check the weather tomorrow morning." The 10-second sentence is "A
satellite orbits the Earth and sends signals to receivers on the ground. That is how the map on your phone knows where you
are standing right now."

## STORY-0325: runtime download and Windows loading

- PASS: archive size 27,162,680 bytes and SHA-256 `dd1eea0b...0156d5` match the plan and DEC-0041.
- PASS: unpacked with `tar -xjf` (bsdtar) into a scratch folder. Layout: one top folder
  `sherpa-onnx-v2.0.3-win-x64-shared-MD-Release` with `bin/` (24 files: executables and DLLs), `lib/` (7 files: DLLs and `.lib`), and
  `include/` (2 headers). 33 files. Total extracted size 80,342,310 bytes, which matches the value in the story Notes.
- PASS: library path check (DEC-0041). `bin/sherpa-onnx-version.exe` ran from `bin/` with `PATH` set to System32 only,
  and reported sherpa-onnx 2.0.3 and onnxruntime 1.28.2 (the bundled DLL). Adapter runs start the binary from `bin/`, so the
  bundled DLLs are found beside it.
- FLAG for the owner and the implementer (not a fail): a copy of `sherpa-onnx-version.exe` placed in an empty folder, with
  `bin` or `lib` on `PATH`, loaded `C:\Windows\System32\onnxruntime.dll` (onnxruntime 1.17.1), not the bundled 1.28.2.
  Windows searches System32 before `PATH`. The `PATH` rule in DEC-0041 protects `sherpa-onnx-c-api.dll` but not
  `onnxruntime.dll`. It only works while the binary stays in `bin/`. The adapter must keep doing that, or add an
  application-directory DLL setting. Recorded here, not changed.
- PASS (tests): `cargo test -p studyfrog-speech` covered `runtime_layout` (5), `lib_path` (5, including
  "windows prepends runtime folders to existing path"), `runtime_failure` (8, including the missing-binary and missing-DLL
  messages). Run log: `speech-tests.log` in the scratch folder. All passed, no failures.
- NOT DONE (owner): the wizard offers the runtime with its size, source and Apache-2.0 notice, and the SHA-256 check
  inside the wizard. This needs a person to click through the wizard. The check here used the plan's URL and digest.
- Already on the story: the Windows end-to-end transcription (checked again below).

## STORY-0322: speech-to-text adapter on a WAV file

- PASS: `cargo test -p studyfrog-speech --test stt_clip -- --nocapture` (not skipped) with `STUDYFROG_STT_BIN` set to
  `bin\sherpa-onnx-offline.exe`, `STUDYFROG_STT_MODELS` set to the app `models` folder, and `STUDYFROG_STT_CLIP` set to the
  fox clip. Result: `speech-to-text clip ran with Parakeet (fallback: false)`, test passed in 8.97 s. Parakeet is the chosen
  model now that its files are present, so the Whisper fallback was not used. An earlier run in this session, before the
  Parakeet files were complete, used Whisper; its result is superseded.
- PASS: stub-file and argument tests in `studyfrog-speech`: `stt_adapter` (4), `stt_args_parse` (5),
  `speech_choice` (9), and the fallback tests (for example `fallback_chooses_whisper_when_parakeet_files_are_missing`).
  These are the stub-file tests the 2026-12-06 record did not re-check. All passed.
- PASS (transcript, fox clip, Parakeet TDT v3 int8, direct run of the same binary with the same arguments the adapter
  builds): `The quick brown fox jumps over the lazy dog. Please check the weather tomorrow morning.` Matches the input
  exactly. RTF 1.722 / 6.820 = 0.252 (wall 8.18 s, including model load).
- PASS (transcript, fox clip, Whisper small int8, fallback path, direct run): `The quick brown fox jumps over the lazy
  dog. Please check the weather tomorrow morning.` Matches the input exactly. RTF 0.612 (wall 9.61 s).
- FAIL (transcript, 10-second answer clip, Parakeet): `As it all I orbits so and sends signals to receivers on the ground.`
  It does not match the input. The second sentence is missing, and "A satellite" is heard as "As it all I". Not a WER.
  Not investigated further. Likely needs a second clip or a decoding check before the owner relies on Parakeet for long
  answers.
- FAIL (transcript, 10-second answer clip, Whisper, direct run): `I say to light orbit source and send signals to receive us on
  the ground. Say it is how the map on your phone is where you are standing right now.` Not an exact match either.
- Latency, 10-second answer (acceptance item 7), measured as a direct run of the runtime on the 10.11 s clip with the
  adapter's arguments, wall clock including model load, 4 threads:
  - Parakeet: 8.03 s, 8.41 s, 9.87 s (RTF 0.241, 0.226, 0.331).
  - Whisper: 11.77 s (wall time / clip length 1.16; the binary's own RTF line was not captured for this run).
  - No budget is set (DEC-0030), and none is stated here. The adapter path (`stt_run`) was not timed separately. The
    acceptance item stays for the owner to review.
- NOT DONE (owner): the stub-file acceptance item is now covered, but the full acceptance list stays open for the owner's
  decision. The 10-second transcript mismatch above is the owner's to judge.

## STORY-0323: push-to-talk microphone recording

- PASS (tests, code path): `cargo test -p studyfrog-speech`: `wav_format` (3), `record_wav_format` (4),
  `record_discard` (5, including `recording_under_0_2_seconds_is_discarded_and_no_file_is_written`,
  `recording_of_exactly_0_2_seconds_is_kept`, and `a_denied_or_failed_device_is_reported_with_its_message`). All passed.
  These use the fake source, so the device path is still a hardware check.
- PASS (carried from 2026-12-06, not re-run here): the device opens the default input and writes 16 kHz mono 16-bit WAV.
- NOT DONE (owner): speaking into the microphone and checking that the WAV plays back the words. This needs a person
  speaking and listening.
- NOT DONE (owner): release within 0.1 s produces no file. This needs a real press and release.
- NOT DONE (owner): disable the microphone in Windows privacy settings and check that a `Device` error appears. Changing
  a system privacy setting is the owner's action, not this check's.

## STORY-0324: push-to-talk button, transcript and state flow

- PASS (tests): `cargo test -p studyfrog-speech` state flow with a fake recorder and a fake adapter: `ptt_flow` (11) and
  `ptt_perform` (8). Covers idle, recording, transcribing, done and failed, the short-recording discard, a fallback run that
  reports the model used, and a failed start. All passed.
- PASS (code path present): the UI wiring is in `crates/studyfrog-ui/src/speech_choice/ptt.rs`.
- NOT DONE (owner): the button shown in the card answer field and disabled with a reason when no model is present, shown on
  screen. This needs a person looking at the window.
- NOT DONE (owner): holding the real button and seeing the transcript appear in the answer field. This needs a person
  pressing the button and checking the screen.

## Commands

```
Invoke-WebRequest runtime URL -> scratch\runtime-dl\sherpa.tar.bz2 (size and Get-FileHash checked)
tar -xjf sherpa.tar.bz2 -C scratch\runtime-x
curl -sSL --retry 20 --retry-all-errors -C - -o <model>.part <huggingface resolve URL>   (Parakeet, then size+SHA-256 check, rename)
System.Speech SpeechSynthesizer.SetOutputToWaveFile (16 kHz, 16-bit, mono) for both clips
CARGO_TARGET_DIR=C:/Users/LouisGoodnews/cargo-target-studyfrog
  STUDYFROG_STT_BIN=...\bin\sherpa-onnx-offline.exe STUDYFROG_STT_MODELS=<app home>\models STUDYFROG_STT_CLIP=<fox clip>
  cargo test -p studyfrog-speech --test stt_clip -- --nocapture
CARGO_TARGET_DIR=... cargo test -p studyfrog-speech --no-fail-fast
```
