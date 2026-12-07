---
id: STORY-0272
type: story
title: "Feature: read cards aloud in English (TTS only)"
status: done
resolution: completed
priority: high
epic: EPIC-083
milestone: null
blocked_by: []
blocks: []
relates_to: []
duplicate_of: null
references: []
commits: [cf45e008, 3d5085b8, 5ac42307, 18ffd907, eb837001, 4f343984, f7307dd7, 57bbabd9, 0255a3fa, 332c8d1f, 0014fe0e]
pull_requests: []
labels: [m14, slm]
estimate: 5
created: 2026-12-02
updated: 2026-12-07
---

# STORY-0272: Feature: read cards aloud in English (TTS only)

## User story

- Use one named English voice of the official Kokoro-82M model, and record the voice id, model version, file hashes and the
  source URLs (model card, licence file of the repository, and the upstream code LICENSE).
- Read a card's English text aloud through the sherpa-onnx runtime of STORY-0269.
- Measure real-time factor on the reference machine, and propose a read-aloud budget from the median. The owner sets the budget.
- Provide a stop control and a no-model state that keeps the card readable.
- Keep all speech offline by default: no network call and no audio file kept on disk.

## Acceptance criteria

- [x] The English voice is one named model from the official hexgrad/Kokoro-82M release, with its voice id, model version, source URL and SHA-256 of each file recorded, and the URL of the model repository's licence file recorded as read (voice `af_heart`, speaker 3, Kokoro-82M v1.0; file SHA-256s in `docs/benchmarks/kokoro-en-spike-2026-12-02/results.md` section 1; the repository's LICENSE URL returns 404, so the licence is read from the model card field and the upstream code LICENSE, accepted by the owner in `DEC-0020`)
- [x] A card's English text is read aloud through the sherpa-onnx release of STORY-0269, or the results file records why not
  (the card control runs `synthesise` on the official v2.0.3 `sherpa-onnx-offline-tts` with the pinned voice; the real read passed on Windows on 2026-12-06 with digest-checked files; device audio output was not heard on this machine)
- [x] Real-time factor is recorded as a median over 5 runs for a fixed English text (five sentences of 10 to 15 words, written into the results file), with the range and the 1-minute load before each run, every run started at a 1-minute load of 2.0 or less; the read-aloud budget is proposed from that median and set only by the owner
- [x] Playback can be stopped: a test shows that the stop control ends the output and that no further audio is queued for the card (`tests/read_state.rs`, `tests/read_stop.rs`, `tests/playback.rs`)
- [x] With default settings, no network call is made while a card is read aloud: a test with network access disabled passes (`tests/no_network.rs` is a static check of the engine, not a run with the adapter disabled; see Progress)
- [x] When the voice model is not installed, the card shows its text, the read-aloud control is disabled with a message, and a test shows that no error dialog is raised (`tests/read_state.rs`: a missing voice is the `NoVoice` state, never `Failed`)
- [x] No audio file is written to the vault or to git: a test shows that the output directory is empty after a read (`tests/runner_fake.rs` on Linux; `tests/real_runtime.rs` on Windows, work folder count 0)

## Resolution

Completed on branch `feat/story-0272-read-aloud` (commits `332c8d1f`, `0014fe0e`). Every criterion is ticked, each with
its test named in the criterion. The Linux gate (CI `check` and `appimage`) passed on `0014fe0e`. The branch is not merged.
Open after closing, for the owner: the read-aloud budget (criterion 3's proposal is in the results file, set by the owner),
and an audible check on a real audio device.

The language rule for German cards is done (DEC-0045, accepted by default, owner may revisit): read-aloud is enabled only when
the item's front-matter `language` is English; a German or unset language disables the control with "Read aloud is English
only for now", and the card keeps its text. Commit: see `commits` (the rule's commit on `feat/story-0272-german-rule`).

## Notes

### Context

EPIC-083 follow-up 6, filed by DEC-0015 (2026-12-02). DEC-0014 accepted English-only read-aloud now, because the official
Kokoro v1.0 release has an English voice set under Apache-2.0 and the owner's English read-aloud does not wait for the German
decision. The German path is the Piper spike (STORY-0270). The English measurement is its own, so the English budget does not
wait for a German figure.

Kokoro's model card excludes synthetic audio from open TTS models and custom voice clones from its training data, and states
"permissive and non-copyrighted audio only" (DEC-0014, Option C; spike results, section 2). The English voice is taken from
the official release only, not from a community fine-tune.

### Progress (2026-12-03)

- Engine in `crates/studyfrog-speech`: model check (presence and recorded size, hashes at install), WAV reader for the runtime's
  16-bit mono output, and a runner that deletes its WAV on every path. Tests: 4 model, 4 runner (fake runtime), 3 WAV,
  1 real read ignored by default (`tests/real_runtime.rs`), which passed once through the installed release and model, inside a
  network namespace with no network.
- Playback (`playback.rs`, rodio per DEC-0020): one fresh player per clip, so replacing a clip never blocks; stop is
  non-blocking. Measured headless (4 tests): a clip starts about 11 ms after it is queued (256 samples at 24 kHz) and stops
  within the rodio control period of 5 ms (120 samples) after `stop`; nothing stays queued after the stop.
  The device path (`open_default`) is written but not run in this environment (no audio device here).
- `control.rs`: the control state as a pure function (enabled, or disabled with a message for a missing model or output; no error value). Three tests. The card widget does not use it yet.
- Still open: the card control and the no-model message in the UI (criteria 2 and 6), the device-level run of playback,
  and the output-directory check during playback (the file is deleted before playback starts, so it holds by construction).

### Progress (2026-12-06)

- UI wiring: a Read aloud button under the card's prompt (`speech_choice/read_view.rs`), a Stop button while reading,
  and a disabled button with the no-voice message when the English voice is not installed. The state flow is pure
  (`studyfrog_speech::read_state`); synthesis runs on the worker (`speech_choice/read_exec.rs`), and playback runs on
  the UI thread (`speech_choice/read_aloud.rs`, output in a thread-local slot). Paths: `read_paths.rs`
  (`speech/sherpa-onnx` and `speech/kokoro-en` under the models folder; the work folder is `cache/read-aloud`).
- Real read on Windows: the official v2.0.3 release (SHA-256 checked against `speech_runtime_plan`) and the four
  Kokoro files (SHA-256 checked against `model.rs`), downloaded to a scratch folder, not the app's models folder.
  `real_runtime` passed, and the work folder was empty afterwards.
- Network: `tests/no_network.rs` checks the manifest and sources for networking crates and sockets. The network was
  not disabled for the Windows run; the earlier network-namespace run of `real_runtime` (Linux, above) is the run
  with the network off.
- Open: the control shows on every card; the English voice reads any card's text, so a German card is read with the
  English voice. Choosing only English cards needs a language rule that the story does not yet have. Playback on an
  audio device was not heard on this machine.

### Design Notes

- Benchmark plan (`docs/guides/BENCHMARKING.md`): the same batch rules as STORY-0269 and STORY-0270 (machine identity,
  quiet gate before every run, 5 runs, medians with ranges, load and busy count in each header), results under
  `docs/benchmarks/speech-spike-<date>-kokoro-en/`.
- Speech output has no budget in BENCHMARKING.md yet. The measurement proposes one; it does not set it.
- The model is downloaded through the wizard's rules (size and source shown, a click, SHA-256, retry), which is EPIC-083 follow-up 7.
- Time to first audio is measured by this story only if the feature is built; the spike STORY-0270 does not claim it.

### Dependencies

- EPIC-083 (research note, privacy position and consent model).
- DEC-0014 (English-only read-aloud now) and DEC-0015 (this filing).
- STORY-0269 (the sherpa-onnx release used for speech output). STORY-0262 (the runtime and the quiet-batch method) is `done`.
- EPIC-067 (reference machine and benchmark rules).

### Open Questions

- The budget for read-aloud is the owner's decision, set from the median in criterion 3.
- The voice choice within the official Kokoro English voices is the owner's decision; the story records the one named voice it uses.
