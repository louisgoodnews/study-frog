---
id: STORY-0322
type: story
title: "Speech-to-text in the app: transcribe push-to-talk audio with the chosen model through sherpa-onnx"
status: in-progress
resolution: null
priority: high
epic: EPIC-083
milestone: null
blocked_by: []
blocks: [STORY-0320]
relates_to: [STORY-0271, STORY-0272, STORY-0321, TASK-0338]
duplicate_of: null
references: [docs/adr/0016-speech-runtime.md, docs/decisions/DEC-0030-speech-runtime-and-models.md, docs/decisions/DEC-0034-whisper-small-int8-for-first-release.md, docs/decisions/DEC-0035-speech-model-choice-in-the-gui.md, crates/studyfrog-speech/src/choice.rs]
commits: []
pull_requests: []
labels: [speech, runtime]
estimate: 8
created: 2026-12-05
updated: 2026-12-25
---

# STORY-0322: Speech-to-text in the app: transcribe push-to-talk audio with the chosen model through sherpa-onnx

## User story

As a learner answering a card aloud, I want my spoken answer turned into text with the model I chose, so that I can check it without typing.

## Background

The app has no speech-to-text code. `studyfrog-speech` covers read-aloud (Kokoro) only, and `studyfrog-ui` does not use
it. Whisper and Parakeet exist only in `tools/speech-spike`. DEC-0030 requires both models to ship, and ADR 0016 sets
the runtime: sherpa-onnx as a child process. The chooser rules (`choice.rs`, STORY-0320) are already on `main`.

## Acceptance criteria

- [x] A sherpa-onnx speech-to-text adapter runs as a child process, following ADR 0016.
- [x] The adapter loads the model the user chose (`SpeechModel` from `choice.rs`), or the fallback when the chosen one
      does not load, and reports which model is in use.
- [x] A push-to-talk recording is transcribed to text, with the model's language handled for German and English.
- [x] A model whose files are missing gives a clear message and does not crash the app.
- [x] Transcription runs off the UI thread and the app stays responsive during it.
- [x] Tests cover the adapter's argument building and the fallback path with stub files, and at least one test
      transcribes a short clip when the model files are present (skipped otherwise, with a logged reason).
- [ ] The latency of a 10-second answer is measured on the reference machine and recorded, without a budget set (DEC-0030).

## Notes

- The model files come from the download step (STORY-0321). Until that lands, the adapter is tested with stub files.
- Parakeet's Windows memory is unmeasured; the adapter must not print a memory figure until it is.
- The RTF figures in `docs/benchmarks/` came from the spike harness. Reuse its invocation, do not copy its scripts.
- Manual check, 2026-12-06, Windows 11 reference machine:
  - Model files: `small-encoder.int8.onnx` (112,442,483 bytes), `small-decoder.int8.onnx` (262,226,114 bytes),
    `small-tokens.txt` (816,730 bytes), all from `csukuangfj/sherpa-onnx-whisper-small`, placed in
    `<models>/speech/whisper-small-int8`. SHA-256 of each matches `speech_stt_plan.rs`. The decoder's first download was
    cut short and was retried; the final file verified.
  - `stt_clip` test run (not skipped): `a_short_clip_is_transcribed_when_the_files_are_present` passed in 5.56 s. The
    adapter used Whisper as the fallback (Parakeet files absent).
  - Clip: the FLEURS clips the spike used are not on this machine, and the audio is not in git. A Windows speech-synthesis
    (SAPI) WAV, 16 kHz mono, of a known sentence was used instead. Transcript: "When you call the meone who is thousands of
    milles are very you are using our satellite" (reference: "When you call someone who is thousands of miles away, you
    are using a satellite."). Not an exact match. This is a plain comparison, not a WER.
  - Latency, 10-second answer: NOT RUN. The one measurement taken, a direct run of the runtime on the 6.4 s synthesised clip,
    took 2.746 s (RTF 0.426). It is not the 10-second answer the acceptance item asks for, so the item stays unchecked.
  - The acceptance item for the test (stub argument tests plus the clip test) stays unchecked: this run covered only the
    clip part; the stub-file tests were not re-checked here.

## Progress (2026-12-07, Haiku agent on branch `speech-stt-push-to-talk-finish`)

- **Met by code and tests:** the child-process adapter (`stt_run.rs`, `stt_args.rs`), the chosen-or-fallback choice and
  the reported model (`Transcript.model`, `Transcript.fallback`), the missing-model value (`SttError::ModelMissing`), the
  off-thread run (`stt_background.rs`, and the worker effect in `studyfrog-ui`), and the tests (`stt_adapter.rs` stub-file
  tests, `stt_args_parse.rs`, `tests/stt_clip.rs`).
- **Code added today:** `stt_args::language_of` maps a card's `language` to German or English, and the push-to-talk
  executor passes it to Whisper (`studyfrog-ui/src/speech_choice/ptt.rs`). Before this, every card was sent as English.
- **Bug fixed today:** the button looked for the runtime under the application home (`<root>/speech/sherpa-onnx`), but the
  wizard unpacks it under the models folder (DEC-0041). The button now uses `runtime_layout::stt_paths_at`. The 2026-12-06
  end-to-end check had set `STUDYFROG_STT_BIN` by hand, so it did not exercise this path.
- **Open, owner, on the reference machine (not done):**
  1. Latency of a 10-second answer through the app's own path (criterion 7, unticked). Record the number, with no budget.
  2. A German clip through the app (Whisper, `language: de` card) and a read of the transcript. Record the words.
  3. A Parakeet run on Windows, once its files are installed by the wizard. The Parakeet path on Windows is unchecked.
- **Not in CI:** the Linux gate (`clippy -D warnings`, tests on Linux) was not run on this Windows machine.
- Machine checks (2026-12-07): docs/manual-checks/speech-machine-checks-2026-12-07.md. The owner's manual checks stay open.

## Progress (2026-12-08, Windows machine checks)

- **Machine checks (2026-12-08, Windows, through the control protocol):** `rehearse speech press|release|record <seconds>` added (commit 2db81966). An 11 s hold while the 10 s clip played out loud captured silence (peak 7, RMS 0.20), so the transcript was empty. The criterion 7 timing is still open: the clip has to reach the microphone. Record: docs/manual-checks/speech-machine-checks-2026-12-08.md. Status stays in-progress; the owner's boxes are unchanged.
- **Transcription through the app (2026-12-08, later):** with Stereo Mix as the default input, a 10 s clip played on the speakers was recorded through the app (peak 29079, RMS 7535) and transcribed by Parakeet: "A satalite orbit source and send signals to receivers". Release to settled text took 7785 ms. The default input was restored to the Microphone Array afterwards (Settings → Sound shows it as the standard device). The timing criterion 7 is still unticked: this run is not the reference-machine measurement, and no budget is set.

## Progress (2026-12-20, AGT-212, read-only verification)

- **Code on `main`, checked by reading only.** The adapter (`stt_run.rs`, `stt_args.rs`, `stt_model.rs`, `stt_background.rs`),
  the German/English mapping (`stt_args::language_of`), the chosen-or-fallback rule, and the stub-file, clip and argument
  tests are all present. No code changed in this pass: the build was not run (DEC-0087), so no test was re-run here.
- **Memory:** no memory figure is printed for any model (`choice_text.rs` shows "not yet measured" for Parakeet).
- **Open, not done in this pass:**
  1. Criterion 7 (10-second answer latency on the reference machine, no budget): still open, owner-run.
  2. `SttError` `Display` strings (`stt_error.rs`) are English literals that reach the UI as `String` through
     `PttState::Failed`. The rule is that user-visible strings come from the catalogue. Fixing it means carrying a typed
     error through `ptt_perform`, `ptt_state` and the answer view, plus catalogue keys. That is a cross-crate change that
     needs a build to verify, so it is left for a follow-up item.
- **Pages dry run:** `scripts/source/pages.py --dry-run` lists no page for the STORY-0322 files. It lists one page outside
  this item, `docs/src/studyfrog_i18n/registry/agent/const_AGENT.md` (from `registry/agent.rs`, c036f6fb).

## Progress (2026-12-20, AGT-236, code-only pass; not built, DEC-0087)

- **Criteria on `main`, checked by reading:** criteria 1 to 6 are met. The adapter is `stt_run.rs` and `stt_args.rs` (bcc7c9c8),
  German mapping is `stt_args::language_of` (821acca2), the fallback and reported model are in `choice.rs` and
  `Transcript`, the off-thread run is `stt_background.rs` and the worker effect, and the stub-file and clip tests are in
  `tests/stt_adapter.rs` and `tests/stt_clip.rs`. Criterion 7 stays open (below).
- **Done in this pass (commit in the READY entry on the forum):** the adapter's errors reach the UI as catalogue messages.
  `SttError::Runtime` carries the exit code and the first error line (it was a string). `stt_fault.rs` maps each
  `SttError` to a `speech-stt-*` key, its arguments and the English text. `Finished::Speech` carries that fault from the
  worker to the UI, which resolves the key with `label_args` in `speech_choice/ptt.rs` before the button state moves.
  The keys are in `locales/en/common.ftl` and `registry/speech.rs`. Test: `tests/stt_fault.rs`. The fake adapter in
  `tests/ptt_common` takes a fault. The English `Display` text is unchanged, so existing assertions still hold.
- **Open, code-only, not in this item's scope:** the answer view's own English strings (`view/run_card/parts/answer.rs`:
  "Speech failed:", "Hold to speak", the recording and transcribing lines) and the model lines in `choice_text.rs`
  belong to STORY-0324's view and need the catalogue passed into the run card. Recorder errors (`ptt_mic.rs`, "the recording
  folder could not be made") and "the application folders are not known" (`speech_choice/ptt.rs`) belong to STORY-0323.
- **Open, owner or hardware:** criterion 7 (latency of a 10-second answer on the reference machine, no budget); the German
  clip through the app; the Parakeet run on Windows. Not decided here.

## Progress (2026-12-21)

Progress (2026-12-21): criteria 1 to 6 are met by code and tests on the branch. Open: criterion 7 (10 s latency on the reference machine), the hardware checks, and a `scripts/check.sh` pass.

## Progress (2026-12-24, `LODEGO_PROPT-IT`)

- Measured `studyfrog-speech/tests/stt_bench.rs` in `--release` on Windows 11 (`LODEGO_PROPT-IT`, `docs/hardware-profile-windows-ref.md`):
  - `10s_resample_wav_roundtrip=41.911 ms`, `discard_0.1s=0.083 ms`, `ptt_fake_dispatch=1.527 ms`.
  - Real `sherpa-onnx` runtime reported `skipped real runtime: weights not installed` (`%LOCALAPPDATA%\studyfrog\models` does not exist on this machine).
- Catalogue & UI wiring completed: `record_fault` (`crates/studyfrog-speech/src/record_fault.rs`), `WizardMsg::OpenAt(Step::Minilm)` (`crates/studyfrog-ui/src/speech_chooser.rs`), and `LangState` threading across `view/run_card/parts/answer.rs` and `speech_choice/ptt.rs`.
- Criterion 7 remains **unchecked**: measuring a live 10-second spoken answer through the real `sherpa-onnx` runtime on `LODEGO_PROPT-IT` awaits external model weights in `%LOCALAPPDATA%\studyfrog\models` and physical microphone input from the owner.
